//! A connection to a server, from the handshake on.

use std::io;

use tokio::io::{AsyncRead, AsyncWrite, BufStream};
use tokio::net::{TcpStream, ToSocketAddrs};

use super::{CLIENT, invalid};
use crate::core::commands::Command;
use crate::core::wire::frame::{
    MAX_FRAME, read_frame, read_preamble, write_frame, write_preamble,
};
use crate::core::wire::handshake::{
    BOOLEAN_VERSION, PROTOCOL_VERSION, encode_hello,
};
use crate::core::wire::{self, root_as_response};

/// A connection to a server, past the handshake.
pub struct Connection<S = BufStream<TcpStream>> {
    stream: S,
    /// The last reply, which [`request`](Self::request)'s result reads in
    /// place.
    buf: Vec<u8>,
    /// The protocol version agreed with the server.
    pub version: u16,
    /// The session's space, if the server said: the one it started in, from
    /// `Welcome`. The prompt reads it before each line, so a reply that
    /// moves the session to another space only needs to update it here.
    pub space: Option<String>,
}

impl Connection {
    /// Connects to `addr` and runs the handshake.
    pub async fn connect(addr: impl ToSocketAddrs) -> io::Result<Self> {
        let stream = TcpStream::connect(addr).await?;
        stream.set_nodelay(true)?;
        let mut connection = Connection::new(BufStream::new(stream));
        connection.handshake().await?;
        Ok(connection)
    }
}

impl<S: AsyncRead + AsyncWrite + Unpin> Connection<S> {
    /// A connection over `stream` that hasn't run the handshake: its
    /// `version` and `space` are unset until [`handshake`](Self::handshake).
    fn new(stream: S) -> Self {
        Connection {
            stream,
            buf: Vec::new(),
            version: 0,
            space: None,
        }
    }

    /// Opens the connection on the client's side: sends the preamble and
    /// `Hello`, offering [`PROTOCOL_VERSION`], and reads the server's
    /// answers. Sets the protocol version the connection uses, and the
    /// space its session starts in if the server says. Fails if the server
    /// speaks another framing or refuses the version, with its message.
    async fn handshake(&mut self) -> io::Result<()> {
        let stream = &mut self.stream;
        write_preamble(stream).await?;
        read_preamble(stream).await?;
        write_frame(stream, &encode_hello(PROTOCOL_VERSION, CLIENT)).await?;
        if !read_frame(stream, &mut self.buf, MAX_FRAME).await? {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        let response = root_as_response(&self.buf).map_err(invalid)?;
        if let Some(welcome) = response.reply_as_welcome() {
            match welcome.version() {
                v if v <= PROTOCOL_VERSION => {
                    self.version = v;
                    self.space = welcome.space().map(String::from);
                    Ok(())
                }
                v => Err(invalid(format!(
                    "server chose version {v}, above the {PROTOCOL_VERSION} offered"
                ))),
            }
        } else if let Some(failed) = response.reply_as_failed() {
            Err(invalid(failed.message()))
        } else {
            Err(invalid("server didn't answer Hello with Welcome"))
        }
    }

    /// Sends `command` and returns the server's reply, read in place from
    /// the connection's buffer until the next request. Refuses, sending
    /// nothing, a command with booleans on a connection older than
    /// [`BOOLEAN_VERSION`], which the server would misread.
    pub async fn request(
        &mut self,
        command: &Command<'_>,
    ) -> io::Result<wire::Response<'_>> {
        if self.version < BOOLEAN_VERSION && command.has_booleans() {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                format!(
                    "the server speaks protocol version {}; booleans need {}",
                    self.version, BOOLEAN_VERSION
                ),
            ));
        }
        write_frame(&mut self.stream, &wire::encode(command)).await?;
        if !read_frame(&mut self.stream, &mut self.buf, MAX_FRAME).await? {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        root_as_response(&self.buf).map_err(invalid)
    }
}

#[cfg(test)]
mod tests {
    use flatbuffers::FlatBufferBuilder;
    use tokio::io::{DuplexStream, duplex};

    use super::*;
    use crate::core::wire::Reason;
    use crate::server::network;

    /// Runs the server's handshake on one end of an in-memory stream, and
    /// `client` on the other.
    async fn connect<T>(
        client: impl AsyncFnOnce(&mut DuplexStream) -> T,
    ) -> (io::Result<u16>, T) {
        let (mut c, mut s) = duplex(1024);
        let mut buf = Vec::new();
        let mut fbb = FlatBufferBuilder::new();
        tokio::join!(
            network::handshake(
                &mut s, &mut buf, &mut fbb, "default", MAX_FRAME
            ),
            client(&mut c)
        )
    }

    /// The reason of the `Failed` the server answers `hello` with.
    async fn refused(c: &mut DuplexStream, hello: &[u8]) -> Reason {
        write_preamble(c).await.unwrap();
        read_preamble(c).await.unwrap();
        write_frame(c, hello).await.unwrap();
        let mut buf = Vec::new();
        read_frame(c, &mut buf, MAX_FRAME).await.unwrap();
        let response = root_as_response(&buf).unwrap();
        response.reply_as_failed().unwrap().reason()
    }

    #[tokio::test]
    async fn both_ends_agree_on_the_version() {
        let (server, client) = connect(async |c| {
            let mut connection = Connection::new(c);
            connection.handshake().await.unwrap();
            (connection.version, connection.space)
        })
        .await;
        assert_eq!(server.unwrap(), PROTOCOL_VERSION);
        assert_eq!(client, (PROTOCOL_VERSION, Some("default".into())));
    }

    /// A server older than `Welcome.space` doesn't say its space; the
    /// client connects anyway.
    #[tokio::test]
    async fn a_welcome_without_a_space_still_connects() {
        let (mut c, mut s) = duplex(1024);
        let server = async {
            read_preamble(&mut s).await.unwrap();
            write_preamble(&mut s).await.unwrap();
            read_frame(&mut s, &mut Vec::new(), MAX_FRAME)
                .await
                .unwrap();
            let mut fbb = FlatBufferBuilder::new();
            let welcome = wire::Welcome::create(
                &mut fbb,
                &wire::WelcomeArgs {
                    version: PROTOCOL_VERSION,
                    ..Default::default()
                },
            );
            let response = wire::Response::create(
                &mut fbb,
                &wire::ResponseArgs {
                    reply_type: wire::Reply::Welcome,
                    reply: Some(welcome.as_union_value()),
                },
            );
            wire::finish_response_buffer(&mut fbb, response);
            write_frame(&mut s, fbb.finished_data()).await.unwrap();
        };
        let mut client = Connection::new(&mut c);
        let (_, handshake) = tokio::join!(server, client.handshake());
        handshake.unwrap();
        assert_eq!((client.version, client.space), (PROTOCOL_VERSION, None));
    }

    /// A client offering a version too old hears why before the server
    /// hangs up.
    #[tokio::test]
    async fn an_unsupported_version_is_refused_with_a_reason() {
        let (server, reason) =
            connect(async |c| refused(c, &encode_hello(0, "old")).await).await;
        assert_eq!(server.unwrap_err().kind(), io::ErrorKind::InvalidData);
        assert_eq!(reason, Reason::UnsupportedVersion);
    }

    #[tokio::test]
    async fn a_connection_must_open_with_hello() {
        let describe = wire::encode(&Command::Describe { space: None });
        let (server, reason) =
            connect(async |c| refused(c, &describe).await).await;
        assert!(server.is_err());
        assert_eq!(reason, Reason::BadRequest);
    }

    /// A peer that isn't a rump client is dropped without a reply.
    #[tokio::test]
    async fn another_protocol_is_dropped() {
        use tokio::io::AsyncWriteExt;
        let (server, _) = connect(async |c| {
            c.write_all(b"GET / HTTP/1.1\r\n\r\n").await.unwrap();
        })
        .await;
        assert_eq!(server.unwrap_err().kind(), io::ErrorKind::InvalidData);
    }

    /// On a connection older than booleans, a command with one is refused
    /// before anything is sent; others go out as before.
    #[tokio::test]
    async fn booleans_need_their_protocol_version() {
        let (c, mut s) = duplex(1024);
        let mut connection = Connection::new(c);
        connection.version = BOOLEAN_VERSION - 1;
        let parser = crate::core::commands::grammar::CommandParser::new();
        let command = parser.parse_str("MATCH {done=TRUE}").unwrap();
        let err = connection.request(&command).await.err().unwrap();
        assert_eq!(err.kind(), io::ErrorKind::Unsupported);
        drop(connection);
        let mut sent = Vec::new();
        tokio::io::AsyncReadExt::read_to_end(&mut s, &mut sent)
            .await
            .unwrap();
        assert!(sent.is_empty(), "sent {} bytes", sent.len());
    }
}
