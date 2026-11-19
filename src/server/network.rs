//! Accepts commands over a socket, like redis or a database.

use std::io::{self, Read, Write};

use flatbuffers::FlatBufferBuilder;

use crate::core::wire::Reason;
use crate::core::wire::frame::{
    read_frame, read_preamble, write_frame, write_preamble,
};
use crate::core::wire::handshake::{decode_hello, negotiate};

use super::registry::Registry;
use super::reply::{encode_failure, encode_welcome};

/// How the server names itself in `Welcome`.
pub const SERVER: &str = concat!("rump ", env!("CARGO_PKG_VERSION"));

/// Serves commands, each connection a session opening spaces from
/// `registry`.
///
/// TODO(#18): listen and serve; for now it fails straight away.
pub fn serve(_registry: &Registry) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "network mode is not implemented yet (#18); use --console",
    ))
}

/// Opens a connection on the server's side: reads and echoes the client's
/// preamble, then answers its `Hello` with `Welcome`. Returns the protocol
/// version the connection uses. Fails, after telling the client why with a
/// `Failed` reply when it can, if the client speaks another framing, opens
/// with another request, or offers only versions too old. `buf` and `fbb`
/// are the connection's, for the requests and replies after.
pub fn handshake<S: Read + Write>(
    stream: &mut S,
    buf: &mut Vec<u8>,
    fbb: &mut FlatBufferBuilder<'_>,
) -> io::Result<u16> {
    read_preamble(stream)?;
    write_preamble(stream)?;
    if !read_frame(stream, buf)? {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    let refuse = |stream: &mut S, fbb, reason, message: String| {
        write_frame(stream, encode_failure(fbb, reason, &message))?;
        Err(io::Error::new(io::ErrorKind::InvalidData, message))
    };
    let hello = match decode_hello(buf) {
        Ok(hello) => hello,
        Err(e) => {
            return refuse(stream, fbb, Reason::BadRequest, e.to_string());
        }
    };
    match negotiate(hello.version()) {
        Ok(version) => {
            write_frame(stream, encode_welcome(fbb, version, SERVER))?;
            Ok(version)
        }
        Err(e) => {
            refuse(stream, fbb, Reason::UnsupportedVersion, e.to_string())
        }
    }
}
