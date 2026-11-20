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

use std::io;
use std::sync::Arc;
use std::time::Duration;

use flatbuffers::FlatBufferBuilder;
use tokio::io::{AsyncRead, AsyncWrite, BufStream};
use tokio::net::{TcpListener, TcpStream};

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

/// Serves connections from `listener` forever, each a session opening
/// spaces from `registry`. A connection that fails is logged and closed;
/// the others carry on. So does a failure to accept one: it's logged, and
/// the server waits a moment (`ACCEPT_BACKOFF`) before accepting again.
pub async fn serve(listener: TcpListener, registry: Arc<Registry>) -> ! {
    // TODO(#53): cap connections, and close idle or stalled ones.
    loop {
        let (stream, peer) = match listener.accept().await {
            Ok(accepted) => accepted,
            Err(e) => {
                eprintln!("rump-server: accepting a connection: {e}");
                tokio::time::sleep(ACCEPT_BACKOFF).await;
                continue;
            }
        };
        let registry = Arc::clone(&registry);
        tokio::spawn(async move {
            if let Err(e) = connection(stream, &registry).await {
                eprintln!("rump-server: {peer}: {e}");
            }
        });
    }
}

/// Runs one client's connection until it closes it.
async fn connection(stream: TcpStream, registry: &Registry) -> io::Result<()> {
    // Requests and replies are small and answered at once: don't hold
    // them back to fill a packet.
    stream.set_nodelay(true)?;
    let mut stream = BufStream::new(stream);
    // Reused for every request and reply on the connection.
    // TODO(#52): shrink them after a large message.
    let mut buf = Vec::new();
    let mut fbb = FlatBufferBuilder::new();

    handshake(&mut stream, &mut buf, &mut fbb).await?;
    let session = Session::new(registry);
    while read_frame(&mut stream, &mut buf).await? {
        match decode(&buf) {
            // TODO(#58): don't block this worker thread on a space's lock.
            Ok(command) => session.execute(command, |result| {
                encode_reply(&mut fbb, &result);
            }),
            Err(e) => {
                encode_failure(&mut fbb, Reason::BadRequest, &e.to_string());
            }
        }
        write_frame(&mut stream, fbb.finished_data()).await?;
    }
    Ok(())
}

/// Opens a connection on the server's side: reads and echoes the client's
/// preamble, then answers its `Hello` with `Welcome`. Returns the protocol
/// version the connection uses. Fails, after telling the client why with a
/// `Failed` reply when it can, if the client speaks another framing, opens with
/// another request, or offers only versions too old. `buf` and `fbb` are the
/// connection's, for the requests and replies after.
pub async fn handshake<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    buf: &mut Vec<u8>,
    fbb: &mut FlatBufferBuilder<'_>,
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
            Ok(version) => (encode_welcome(fbb, version, SERVER), Ok(version)),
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
