//! Connects to a server and sends it commands. A stub for now: TODO(#19).

use std::io::{self, Read, Write};

use crate::core::wire::frame::{
    read_frame, read_preamble, write_frame, write_preamble,
};
use crate::core::wire::handshake::{PROTOCOL_VERSION, encode_hello};
use crate::core::wire::root_as_response;

/// How the client names itself in `Hello`.
pub const CLIENT: &str = concat!("rump ", env!("CARGO_PKG_VERSION"));

/// Does nothing yet.
pub fn run() {}

/// Opens a connection on the client's side: sends the preamble and
/// `Hello`, offering [`PROTOCOL_VERSION`], and reads the server's answers.
/// Returns the protocol version the connection uses. Fails if the server
/// speaks another framing or refuses the version, with its message.
pub fn handshake(stream: &mut (impl Read + Write)) -> io::Result<u16> {
    write_preamble(stream)?;
    read_preamble(stream)?;
    write_frame(stream, &encode_hello(PROTOCOL_VERSION, CLIENT))?;
    let mut buf = Vec::new();
    if !read_frame(stream, &mut buf)? {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    let invalid =
        |message: String| io::Error::new(io::ErrorKind::InvalidData, message);
    let response =
        root_as_response(&buf).map_err(|e| invalid(e.to_string()))?;
    if let Some(welcome) = response.reply_as_welcome() {
        match welcome.version() {
            v if v <= PROTOCOL_VERSION => Ok(v),
            v => Err(invalid(format!(
                "server chose version {v}, above the {PROTOCOL_VERSION} offered"
            ))),
        }
    } else if let Some(failed) = response.reply_as_failed() {
        Err(invalid(failed.message().to_string()))
    } else {
        Err(invalid(
            "server didn't answer Hello with Welcome".to_string(),
        ))
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::net::UnixStream;
    use std::thread;

    use flatbuffers::FlatBufferBuilder;

    use super::*;
    use crate::core::wire::Reason;
    use crate::server::network;

    /// Runs the server's handshake on one end of a socket pair, and `client`
    /// on the other.
    fn connect<T: Send + 'static>(
        client: impl FnOnce(&mut UnixStream) -> T + Send + 'static,
    ) -> (io::Result<u16>, T) {
        let (mut c, mut s) = UnixStream::pair().unwrap();
        let client = thread::spawn(move || client(&mut c));
        let server = network::handshake(
            &mut s,
            &mut Vec::new(),
            &mut FlatBufferBuilder::new(),
        );
        (server, client.join().unwrap())
    }

    #[test]
    fn both_ends_agree_on_the_version() {
        let (server, client) = connect(handshake);
        assert_eq!(server.unwrap(), PROTOCOL_VERSION);
        assert_eq!(client.unwrap(), PROTOCOL_VERSION);
    }

    /// A client offering a version too old hears why before the server hangs up.
    #[test]
    fn an_unsupported_version_is_refused_with_a_reason() {
        let (server, reason) = connect(|c| {
            write_preamble(c).unwrap();
            read_preamble(c).unwrap();
            write_frame(c, &encode_hello(0, "old")).unwrap();
            let mut buf = Vec::new();
            read_frame(c, &mut buf).unwrap();
            root_as_response(&buf)
                .unwrap()
                .reply_as_failed()
                .unwrap()
                .reason()
        });
        assert_eq!(server.unwrap_err().kind(), io::ErrorKind::InvalidData);
        assert_eq!(reason, Reason::UnsupportedVersion);
    }

    #[test]
    fn a_connection_must_open_with_hello() {
        let (server, reason) = connect(|c| {
            write_preamble(c).unwrap();
            read_preamble(c).unwrap();
            let describe =
                crate::core::commands::Command::Describe { space: None };
            write_frame(c, &crate::core::wire::encode(&describe)).unwrap();
            let mut buf = Vec::new();
            read_frame(c, &mut buf).unwrap();
            root_as_response(&buf)
                .unwrap()
                .reply_as_failed()
                .unwrap()
                .reason()
        });
        assert!(server.is_err());
        assert_eq!(reason, Reason::BadRequest);
    }

    /// A peer that isn't a rump client is dropped without a reply.
    #[test]
    fn another_protocol_is_dropped() {
        let (server, _) =
            connect(|c| c.write_all(b"GET / HTTP/1.1\r\n\r\n").unwrap());
        assert_eq!(server.unwrap_err().kind(), io::ErrorKind::InvalidData);
    }
}
