//! Accepts commands over TCP, like redis or a database.
//!
//! Each connection is a tokio task on a multi-threaded runtime, and a
//! [`Session`] of its own. A connection opens with the handshake, then
//! runs one request at a time: read a frame, decode it, execute it, write
//! the reply. Replies go back in request order, so a client may send
//! several before reading.
//!
//! Executing is synchronous: a command takes its space's locks briefly,
//! inside the task, and never across an `.await`.
//!
//! Logs: each connection's events are in a `conn` span carrying its id,
//! `conn_id`, unique for the server's life, and the client's address.
//! Opening and closing are `info`; each request is a
//! `debug` event with its command, duration and reply size; a client
//! that misbehaves is a `warn`, one that hangs up partway through a
//! message only a `debug`.

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use flatbuffers::FlatBufferBuilder;
use tokio::io::{AsyncRead, AsyncWrite, BufStream};
use tokio::net::{TcpListener, TcpStream};
use tracing::{debug, error, info, warn};

use crate::core::wire::frame::{
    read_frame, read_preamble, write_frame, write_preamble,
};
use crate::core::wire::handshake::{decode_hello, negotiate};
use crate::core::wire::{Reason, decode};

use super::registry::Registry;
use super::reply::{encode_failure, encode_reply, encode_welcome};
use super::session::Session;

/// How the server names itself in `Welcome`.
pub const SERVER: &str = concat!("rump ", env!("CARGO_PKG_VERSION"));

/// How long to stop accepting after accepting fails, e.g. because the
/// process is out of file descriptors, so the server doesn't spin while
/// open connections close.
const ACCEPT_BACKOFF: Duration = Duration::from_millis(100);

/// Serves connections from `listener` forever, each a session opening spaces
/// from `registry`. A connection that fails is logged and closed; the others
/// carry on. So does a failure to accept one: it's logged, and the server waits
/// a moment (`ACCEPT_BACKOFF`) before accepting again.
pub async fn serve(listener: TcpListener, registry: Arc<Registry>) -> ! {
    // Numbers connections from 1, in the order they're accepted, so logs tell
    // apart two connections from one address, e.g. after a client reconnects
    // from the same port.
    let mut ids = 1u64..;
    // TODO(#53): cap connections, and close idle or stalled ones.
    loop {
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
        ));
    }
}

/// Runs one connection until it ends, and logs how it ended. Every event
/// of the connection is in its `conn` span.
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
) {
    info!("accepted");
    let opened = Instant::now();
    match connection(stream, &registry).await {
        Ok(requests) => info!(requests, elapsed = ?opened.elapsed(), "closed"),
        // Hung up partway through a message: a health check or port probe,
        // or a client that died. Not ours.
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => {
            debug!("closed mid-message");
        }
        Err(e) => warn!(error = %e, "failed"),
    }
}

/// Runs one client's connection until it closes it, and returns how many
/// requests it made after the handshake.
async fn connection(stream: TcpStream, registry: &Registry) -> io::Result<u64> {
    // Requests and replies are small and answered at once: don't hold them back
    // to fill a packet.
    stream.set_nodelay(true)?;
    let mut stream = BufStream::new(stream);

    // Reused for every request and reply on the connection.
    // TODO(#52): shrink them after a large message.
    let mut buf = Vec::new();
    let mut fbb = FlatBufferBuilder::new();

    // Before the handshake, which tells the client the session's space.
    let session = Session::new(registry);
    let space = &session.space().name;
    let version = handshake(&mut stream, &mut buf, &mut fbb, space).await?;
    debug!(version, "handshake");
    let mut requests = 0;

    while read_frame(&mut stream, &mut buf).await? {
        requests += 1;

        let started = Instant::now();

        let command = match decode(&buf) {
            Ok(command) => {
                let keyword = command.keyword();
                // TODO(#58): don't block this worker thread on a space's lock.
                session.execute(command, |result| {
                    encode_reply(&mut fbb, &result);
                });
                keyword
            }
            Err(e) => {
                warn!(error = %e, "request rejected");
                encode_failure(&mut fbb, Reason::BadRequest, &e.to_string());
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

        write_frame(&mut stream, reply).await?;
    }
    Ok(requests)
}

/// Opens a connection on the server's side: reads and echoes the client's
/// preamble, then answers its `Hello` with `Welcome`. Returns the protocol
/// version the connection uses. Fails, after telling the client why with a
/// `Failed` reply when it can, if the client speaks another framing, opens with
/// another request, or offers only versions too old. `buf` and `fbb` are the
/// connection's, for the requests and replies after; `space` is the one its
/// session starts in.
pub async fn handshake<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    buf: &mut Vec<u8>,
    fbb: &mut FlatBufferBuilder<'_>,
    space: &str,
) -> io::Result<u16> {
    read_preamble(stream).await?;
    write_preamble(stream).await?;
    if !read_frame(stream, buf).await? {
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
