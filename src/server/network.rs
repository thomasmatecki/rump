//! Accepts commands over TCP, like redis or a database.
//!
//! Each connection is a tokio task on a multi-threaded runtime, and a
//! [`Session`] of its own. A connection opens with the handshake, then
//! runs one request at a time: read a frame, decode it, execute it, write
//! the reply. Replies go back in request order, so a client may send
//! several before reading.
//!
//! Executing is synchronous: a command takes its space's locks inside the
//! task, and never across an `.await`. It runs in
//! [`block_in_place`](tokio::task::block_in_place), so a command waiting
//! for a lock doesn't stall the worker's other connections: the runtime
//! hands them to another thread. On a current-thread runtime, where that
//! panics, commands run directly and a wait blocks every connection.
//!
//! Logs: each connection's events are in a `conn` span carrying its id,
//! `conn_id`, unique for the server's life, and the client's address.
//! Opening and closing are `info`, closing an idle one included; each
//! request is a `debug` event with its command, duration and reply size; a
//! client that misbehaves is a `warn`, as is closing one that stalls
//! mid-message, and one that hangs up partway through a message only a
//! `debug`. Reaching the connection limit is a `warn`, as accepting pauses
//! until a connection closes, and accepting again an `info` with how long
//! it paused.
//!
//! [`Limits`] bound what clients can hold: how many connections are open
//! at once, how long one may sit idle between messages, and how long a
//! message may take to arrive or be sent once begun.

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use flatbuffers::FlatBufferBuilder;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, BufStream};
use tokio::net::{TcpListener, TcpStream};
use tokio::runtime::{Handle, RuntimeFlavor};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::timeout;
use tracing::{debug, debug_span, error, info, warn};

use crate::core::wire::frame::{
    MAX_FRAME, read_frame, read_preamble, write_frame, write_preamble,
};
use crate::core::wire::handshake::{decode_hello, negotiate};
use crate::core::wire::{Reason, decode};

use super::registry::Registry;
use super::reply::{encode_failure, encode_reply, encode_welcome};
use super::session::Session;
use super::space::Space;

/// How the server names itself in `Welcome`.
pub const SERVER: &str = concat!("rump ", env!("CARGO_PKG_VERSION"));

/// How long to stop accepting after accepting fails, e.g. because the
/// process is out of file descriptors, so the server doesn't spin while
/// open connections close.
const ACCEPT_BACKOFF: Duration = Duration::from_millis(100);

/// The most memory a connection's buffers keep between requests. A larger
/// message grows them while it's handled, then they're shrunk back.
const KEEP_BUFFERS: usize = 64 << 10;

/// The default for [`Limits::max_connections`].
pub const MAX_CONNECTIONS: usize = 10_000;

/// The default for [`Limits::idle_timeout`].
pub const IDLE_TIMEOUT: Duration = Duration::from_secs(5 * 60);

/// The default for [`Limits::frame_deadline`].
pub const FRAME_DEADLINE: Duration = Duration::from_secs(30);

/// Bounds on what clients can hold of the server.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// The most connections open at once, at least 1. At the limit the server
    /// stops accepting, and new clients wait in the listen backlog until a
    /// connection closes.
    pub max_connections: usize,
    /// How long a connection may wait for the client to start a message,
    /// including the handshake, before it's closed. `None` waits for ever.
    pub idle_timeout: Option<Duration>,
    /// How long a message may take to arrive, once its first byte has, or to
    /// be sent, before the connection is closed. The handshake counts as one.
    pub frame_deadline: Duration,
    /// The longest message a client may send, in bytes, at most
    /// [`MAX_FRAME`]. A connection that announces a longer one is closed.
    pub max_frame: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_connections: MAX_CONNECTIONS,
            idle_timeout: Some(IDLE_TIMEOUT),
            frame_deadline: FRAME_DEADLINE,
            max_frame: MAX_FRAME,
        }
    }
}

/// Why the server closed a connection on a [`Limits`] timeout.
#[derive(Debug, thiserror::Error)]
enum Timeout {
    #[error("idle for too long")]
    Idle,
    #[error("too slow to finish a message")]
    Stalled,
}

impl From<Timeout> for io::Error {
    fn from(timeout: Timeout) -> Self {
        io::Error::new(io::ErrorKind::TimedOut, timeout)
    }
}

/// Serves connections from `listener` forever, each a session opening spaces
/// from `registry`, within `limits`. A connection that fails is logged and
/// closed; the others carry on. So does a failure to accept one: it's logged,
/// and the server waits a moment (`ACCEPT_BACKOFF`) before accepting again.
pub async fn serve(
    listener: TcpListener,
    registry: Arc<Registry>,
    limits: Limits,
) -> ! {
    // Numbers connections from 1, in the order they're accepted, so logs tell
    // apart two connections from one address, e.g. after a client reconnects
    // from the same port.
    let mut ids = 1u64..;
    // A permit per open connection, taken before accepting it: at the limit,
    // new clients queue in the kernel's listen backlog.
    let slots = Arc::new(Semaphore::new(limits.max_connections));
    loop {
        let permit = match Arc::clone(&slots).try_acquire_owned() {
            Ok(permit) => permit,
            Err(_) => {
                warn!(
                    max_connections = limits.max_connections,
                    "connection limit reached, not accepting until one closes"
                );
                let waiting = Instant::now();
                let permit = Arc::clone(&slots)
                    .acquire_owned()
                    .await
                    .expect("the semaphore is never closed");
                info!(paused = ?waiting.elapsed(), "accepting again");
                permit
            }
        };
        let (stream, peer) = match listener.accept().await {
            Ok(accepted) => accepted,
            Err(e) => {
                error!(error = %e, "accept failed");
                tokio::time::sleep(ACCEPT_BACKOFF).await;
                continue;
            }
        };
        let conn_id = ids.next().expect("u64 ids outlast the server");
        tokio::spawn(serve_connection(
            stream,
            peer,
            conn_id,
            Arc::clone(&registry),
            limits,
            permit,
        ));
    }
}

/// Runs one connection until it ends, and logs how it ended. Every event
/// of the connection is in its `conn` span. Holds `_permit`, its slot under
/// [`Limits::max_connections`], until then.
#[tracing::instrument(
    name = "conn",
    skip_all,
    fields(conn_id = conn_id, peer = %peer)
)]
async fn serve_connection(
    stream: TcpStream,
    peer: SocketAddr,
    conn_id: u64,
    registry: Arc<Registry>,
    limits: Limits,
    _permit: OwnedSemaphorePermit,
) {
    info!("accepted");
    let opened = Instant::now();
    match connection(stream, conn_id, &registry, &limits).await {
        Ok(requests) => info!(requests, elapsed = ?opened.elapsed(), "closed"),
        // Hung up partway through a message: a health check or port probe,
        // or a client that died. Not ours.
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => {
            debug!("closed mid-message");
        }
        Err(e) => match e.get_ref().and_then(|e| e.downcast_ref()) {
            Some(Timeout::Idle) => info!(
                idle_timeout = ?limits.idle_timeout,
                elapsed = ?opened.elapsed(),
                "closed idle"
            ),
            Some(Timeout::Stalled) => warn!(
                frame_deadline = ?limits.frame_deadline,
                elapsed = ?opened.elapsed(),
                "closed stalled"
            ),
            None => warn!(error = %e, "failed"),
        },
    }
}

/// Runs one client's connection until it closes it, and returns how many
/// requests it made after the handshake. Each request is its own trace: see
/// the `request` span below. Fails with a [`Timeout`] if the
/// client idles or stalls past `limits`, and closes it if it sends a frame
/// over `limits.max_frame`.
async fn connection(
    stream: TcpStream,
    conn_id: u64,
    registry: &Registry,
    limits: &Limits,
) -> io::Result<u64> {
    // Requests and replies are small and answered at once: don't hold them back
    // to fill a packet.
    stream.set_nodelay(true)?;
    let mut stream = BufStream::new(stream);

    // Reused for every request and reply on the connection, and shrunk after
    // a large one.
    let mut buf = Vec::new();
    let mut fbb = FlatBufferBuilder::new();

    let deadline = limits.frame_deadline;
    let max_frame = limits.max_frame;

    // Before the handshake, which tells the client the session's space.
    let session = Session::new(registry);
    let space = session.space();
    idle(&mut stream, limits.idle_timeout).await?;
    let handshake =
        handshake(&mut stream, &mut buf, &mut fbb, space, max_frame);
    let version = within(deadline, handshake).await?;
    debug!(version, "handshake");
    // `block_in_place` needs the multi-threaded runtime, and panics on others.
    let handle = Handle::current();

    let mut requests = 0;

    loop {
        idle(&mut stream, limits.idle_timeout).await?;
        if !within(deadline, read_frame(&mut stream, &mut buf, max_frame))
            .await?
        {
            break;
        }
        requests += 1;

        // A root, not a child of `conn`: a connection lasts as long as its
        // client, and its trace would only reach Tempo, root last, when it
        // closed, and past Tempo's 5 MB cap not at all. So each request is
        // its own trace, linked to its connection's. `conn_id` gives the
        // logs what `conn` would have.
        let span = debug_span!(parent: None, "request", conn_id);
        #[cfg(feature = "traces")]
        crate::core::telemetry::link_to_current(&span);
        let entered = span.enter();

        let started = Instant::now();

        let command = match decode(&buf) {
            Ok(request) => {
                let keyword = request.keyword();
                let execute = || {
                    encode_reply(&mut fbb, &session.execute(request));
                };
                if handle.runtime_flavor() == RuntimeFlavor::MultiThread {
                    tokio::task::block_in_place(execute);
                } else {
                    execute();
                }
                keyword
            }
            Err(e) => {
                warn!(error = %e, "request rejected");
                encode_failure(&mut fbb, e.reason(), &e.to_string());
                "invalid"
            }
        };

        let reply = fbb.finished_data();

        debug!(
            command,
            elapsed = ?started.elapsed(),
            request_bytes = buf.len(),
            reply_bytes = reply.len(),
            "request",
        );
        // Not held across the `.await`, which may resume on another thread.
        drop(entered);

        within(deadline, write_frame(&mut stream, reply)).await?;
        shrink(&mut buf, &mut fbb, KEEP_BUFFERS);
    }
    Ok(requests)
}

/// Waits, for at most `idle_timeout`, until the client starts its next
/// message or closes the stream. What arrives stays buffered for the read.
async fn idle(
    stream: &mut BufStream<TcpStream>,
    idle_timeout: Option<Duration>,
) -> io::Result<()> {
    let ready = stream.fill_buf();
    let Some(idle_timeout) = idle_timeout else {
        return ready.await.map(drop);
    };
    match timeout(idle_timeout, ready).await {
        Ok(ready) => ready.map(drop),
        Err(_) => Err(Timeout::Idle.into()),
    }
}

/// Runs `io`, reading or writing a message, failing if it takes longer than
/// `deadline`.
async fn within<T>(
    deadline: Duration,
    io: impl Future<Output = io::Result<T>>,
) -> io::Result<T> {
    timeout(deadline, io).await.map_err(|_| Timeout::Stalled)?
}

/// Opens a connection on the server's side: reads and echoes the client's
/// preamble, then answers its `Hello` with `Welcome`. Returns the protocol
/// version the connection uses. Fails, after telling the client why with a
/// `Failed` reply when it can, if the client speaks another framing, opens with
/// another request, or offers only versions too old. `buf` and `fbb` are the
/// connection's, for the requests and replies after; `space` is the one its
/// session starts in, and `max_frame` the connection's limit on frames.
pub async fn handshake<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    buf: &mut Vec<u8>,
    fbb: &mut FlatBufferBuilder<'_>,
    space: &Space,
    max_frame: usize,
) -> io::Result<u16> {
    read_preamble(stream).await?;
    write_preamble(stream).await?;
    if !read_frame(stream, buf, max_frame).await? {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    let (reply, outcome) = match decode_hello(buf) {
        Err(e) => {
            let message = e.to_string();
            let reply = encode_failure(fbb, Reason::BadRequest, &message);
            (reply, Err(message))
        }
        Ok(hello) => match negotiate(hello.version()) {
            Ok(version) => {
                (encode_welcome(fbb, version, SERVER, space), Ok(version))
            }
            Err(e) => {
                let message = e.to_string();
                let reply =
                    encode_failure(fbb, Reason::UnsupportedVersion, &message);
                (reply, Err(message))
            }
        },
    };
    write_frame(stream, reply).await?;
    outcome
        .map_err(|message| io::Error::new(io::ErrorKind::InvalidData, message))
}

/// Frees a connection's buffers, once a request is answered, if its request
/// or reply grew them past `keep` bytes. Small ones are left to reuse.
///
/// A builder's buffer can't be shrunk, or its size read, so one is replaced
/// if its reply was over `keep`. It doubles as it grows, from one byte, so
/// one whose replies stayed under a power of two `keep` holds at most `keep`.
fn shrink(buf: &mut Vec<u8>, fbb: &mut FlatBufferBuilder<'_>, keep: usize) {
    if buf.capacity() > keep {
        buf.clear();
        buf.shrink_to(keep);
    }
    if fbb.unfinished_data().len() > keep {
        *fbb = FlatBufferBuilder::new();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;
    use std::thread;

    use super::*;
    use crate::client::{Connection, Printed};
    use crate::core::commands::grammar::CommandParser;

    /// A reply of `len` bytes or more.
    fn reply(fbb: &mut FlatBufferBuilder<'_>, len: usize) {
        encode_failure(fbb, Reason::BadRequest, &"x".repeat(len));
    }

    #[test]
    fn shrink_frees_buffers_a_large_message_grew() {
        let mut buf = vec![0; 1 << 20];
        let mut fbb = FlatBufferBuilder::new();
        reply(&mut fbb, 1 << 20);

        shrink(&mut buf, &mut fbb, KEEP_BUFFERS);
        assert!(buf.capacity() <= KEEP_BUFFERS, "{}", buf.capacity());
        let (builder, _) = fbb.collapse();
        assert!(builder.len() <= KEEP_BUFFERS, "{}", builder.len());
    }

    #[test]
    fn shrink_keeps_small_buffers() {
        let mut buf = Vec::with_capacity(1024);
        buf.extend_from_slice(b"request");
        let mut fbb = FlatBufferBuilder::new();
        reply(&mut fbb, KEEP_BUFFERS / 2);
        let before = fbb.finished_data().as_ptr();

        shrink(&mut buf, &mut fbb, KEEP_BUFFERS);
        assert_eq!(buf.capacity(), 1024);
        // Still the same builder, holding its reply.
        assert_eq!(fbb.finished_data().as_ptr(), before);
        let (builder, _) = fbb.collapse();
        assert!(builder.len() <= KEEP_BUFFERS, "{}", builder.len());
    }

    /// How long the test holds a space's lock before giving up on the
    /// request that shouldn't wait for it.
    const HOLD: Duration = Duration::from_secs(10);

    /// Sends `text` and prints the reply as the client does.
    async fn send(connection: &mut Connection, text: &str) -> String {
        let command = CommandParser::new().parse_str(text).unwrap();
        let response = connection.request(command).await.unwrap();
        Printed(response).to_string()
    }

    /// Requests waiting for one space's lock, more of them than there are
    /// workers, don't stall a request on another space.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn waiting_for_a_lock_stalls_only_its_space() {
        let registry = Arc::new(Registry::default());
        let busy = registry.open("busy");
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(serve(listener, Arc::clone(&registry), Limits::default()));

        // A thread holds `busy`'s lock until told to let go, or for `HOLD`
        // if the rest of the test stalls, and says when it let go.
        let released = Arc::new(AtomicBool::new(false));
        let (held_tx, held_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel::<()>();
        let holder = thread::spawn({
            let released = Arc::clone(&released);
            move || {
                let guard = busy.lock_schema();
                held_tx.send(()).unwrap();
                let _ = release_rx.recv_timeout(HOLD);
                released.store(true, Ordering::SeqCst);
                drop(guard);
            }
        });
        held_rx.recv().unwrap();

        // Each waits for `busy`'s lock, on a connection of its own.
        let mut waiting = Vec::new();
        for _ in 0..4 {
            waiting.push(tokio::spawn(async move {
                let mut c = Connection::connect(addr).await.unwrap();
                send(&mut c, "DESCRIBE busy").await
            }));
        }
        // Gives them time to reach the lock, so that without the fix they
        // occupy every worker. With it, this test passes however long they
        // take.
        tokio::time::sleep(Duration::from_millis(100)).await;

        let mut c = Connection::connect(addr).await.unwrap();
        assert_eq!(send(&mut c, "MATCH {a=1}").await, "<<[\n]");
        assert!(
            !released.load(Ordering::SeqCst),
            "answered only once busy's lock was released"
        );

        release_tx.send(()).unwrap();
        holder.join().unwrap();
        for w in waiting {
            assert_eq!(w.await.unwrap(), "<<{\n    fields={\n    }\n}");
        }
    }
}
