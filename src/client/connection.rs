//! A connection to a server, from the handshake on.

use std::io;

use tokio::io::{AsyncRead, AsyncWrite, BufStream};
use tokio::net::{TcpStream, ToSocketAddrs};

use super::schema::SchemaCache;
use super::{CLIENT, invalid};
use crate::core::commands::Command;
use crate::core::request::Request;
use crate::core::schema::FieldId;
use crate::core::wire::frame::{
    MAX_FRAME, read_frame, read_preamble, write_frame, write_preamble,
};
use crate::core::wire::handshake::{PROTOCOL_VERSION, encode_hello};
use crate::core::wire::{self, Reason, root_as_response};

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
    /// The ids of the session space's fields, which a `MATCH` sends in
    /// place of their names.
    schema: SchemaCache,
}

impl Connection {
    /// Connects to `addr`, runs the handshake, and learns the field ids of
    /// the session's space.
    pub async fn connect(addr: impl ToSocketAddrs) -> io::Result<Self> {
        let stream = TcpStream::connect(addr).await?;
        stream.set_nodelay(true)?;
        let mut connection = Connection::new(BufStream::new(stream));
        connection.handshake().await?;
        connection.refresh().await?;
        Ok(connection)
    }

    /// Whether the server has closed the connection, as it does when it
    /// stops, restarts or times the client out. The kernel has its FIN, or
    /// a reset, as soon as it arrives, but a client waiting at its prompt
    /// isn't reading. So this peeks, without blocking: no bytes, or an
    /// error, means closed; a connection with nothing to read is open.
    pub async fn is_closed(&self) -> bool {
        let stream = self.stream.get_ref();
        let mut byte = [0; 1];
        tokio::select! {
            biased;
            peeked = stream.peek(&mut byte) => !matches!(peeked, Ok(n) if n > 0),
            // Yields once, so the runtime polls for the socket's events
            // that arrived while it was idle, then gives up on the peek.
            () = tokio::task::yield_now() => false,
        }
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
            schema: SchemaCache::default(),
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
                    self.schema = SchemaCache::new(welcome.epoch());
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
    /// the connection's buffer until the next request.
    ///
    /// A `MATCH` sends each attribute, and an `INSERT` each term, whose
    /// field's id the connection knows by id; an `INSERT`'s document stays
    /// by name. If the server says the ids are stale, as after a restart,
    /// the connection learns the space's ids again and resends the command
    /// with those.
    pub async fn request(
        &mut self,
        command: Command<'_>,
    ) -> io::Result<wire::Response<'_>> {
        let describes_ours = match command {
            Command::Describe { space } => {
                space.is_none() || space == self.space.as_deref()
            }
            _ => false,
        };
        match command {
            Command::Match { assignment } => {
                let request = self.schema.bind_match(&assignment);
                self.send(&request).await?;
                if self.failed_with(Reason::StaleSchema) {
                    self.refresh().await?;
                    let request = self.schema.bind_match(&assignment);
                    self.send(&request).await?;
                }
            }
            Command::Insert { expr, document } => {
                let (expr, epoch) = self.schema.bind_expr(expr);
                let request = Request::Insert {
                    expr,
                    document,
                    epoch,
                };
                self.send(&request).await?;
                if self.failed_with(Reason::StaleSchema)
                    && let Request::Insert { expr, document, .. } = request
                {
                    let expr = self.schema.unbind_expr(expr);
                    self.refresh().await?;
                    let (expr, epoch) = self.schema.bind_expr(expr);
                    let request = Request::Insert {
                        expr,
                        document,
                        epoch,
                    };
                    self.send(&request).await?;
                }
            }
            command => self.send(&command.into()).await?,
        }
        self.learn(describes_ours);
        root_as_response(&self.buf).map_err(invalid)
    }

    /// Writes `request` and reads the reply into `buf`.
    async fn send(&mut self, request: &Request<'_>) -> io::Result<()> {
        write_frame(&mut self.stream, &wire::encode(request)).await?;
        if !read_frame(&mut self.stream, &mut self.buf, MAX_FRAME).await? {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        Ok(())
    }

    /// Whether the reply in `buf` is a failure for `reason`.
    fn failed_with(&self, reason: Reason) -> bool {
        root_as_response(&self.buf)
            .ok()
            .and_then(|r| r.reply_as_failed())
            .is_some_and(|f| f.reason() == reason)
    }

    /// Learns every field id of the session's space, with its epoch, from
    /// a `DESCRIBE`.
    async fn refresh(&mut self) -> io::Result<()> {
        let describe = Request::Describe {
            space: None,
            from: FieldId::FIRST,
        };
        self.send(&describe).await?;
        self.learn(true);
        Ok(())
    }

    /// Learns the ids the reply in `buf` gives for the session's space: an
    /// `INSERT`'s new fields, or, if `describes_ours`, a `DESCRIBE` of it.
    fn learn(&mut self, describes_ours: bool) {
        let Ok(response) = root_as_response(&self.buf) else {
            return;
        };
        if let Some(added) =
            response.reply_as_inserted().and_then(|i| i.added())
        {
            self.schema.learn(added);
        } else if let Some(described) = response.reply_as_described()
            && describes_ours
        {
            self.schema.learn_described(described);
        }
    }
}

#[cfg(test)]
mod tests {
    use flatbuffers::FlatBufferBuilder;
    use std::time::Duration;

    use tokio::io::{DuplexStream, duplex};
    use tokio::net::TcpListener;

    use super::*;
    use crate::core::schema::FieldId;
    use crate::core::wire::Reason;
    use crate::server::engine::DnfEngine;
    use crate::server::network;
    use crate::server::space::Space;

    /// Runs the server's handshake on one end of an in-memory stream, and
    /// `client` on the other.
    async fn connect<T>(
        client: impl AsyncFnOnce(&mut DuplexStream) -> T,
    ) -> (io::Result<u16>, T) {
        let (mut c, mut s) = duplex(1024);
        let mut buf = Vec::new();
        let mut fbb = FlatBufferBuilder::new();
        let space = Space::new("default", DnfEngine::new());
        tokio::join!(
            network::handshake(&mut s, &mut buf, &mut fbb, &space, MAX_FRAME),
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
        let describe = wire::encode(&Request::Describe {
            space: None,
            from: FieldId::FIRST,
        });
        let (server, reason) =
            connect(async |c| refused(c, &describe).await).await;
        assert!(server.is_err());
        assert_eq!(reason, Reason::BadRequest);
    }

    /// A server on a free port, for the tests that cache ids.
    async fn server() -> std::net::SocketAddr {
        let listener =
            tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let registry =
            std::sync::Arc::new(crate::server::registry::Registry::default());
        tokio::spawn(network::serve(listener, registry, Default::default()));
        addr
    }

    /// Runs `text`, and prints the reply.
    async fn send(c: &mut Connection, text: &str) -> String {
        let command = crate::core::commands::grammar::CommandParser::new()
            .parse_str(text)
            .unwrap();
        crate::client::Printed(c.request(command).await.unwrap()).to_string()
    }

    /// From its own `INSERT`s, and from a `DESCRIBE` when it connects.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_connection_learns_the_spaces_ids() {
        let addr = server().await;
        let mut first = Connection::connect(addr).await.unwrap();
        assert_eq!(first.schema.id("a"), None);
        send(&mut first, "INSERT a = 1 AND b = 'x' MATCHING {id=1}").await;
        assert_eq!(first.schema.id("a"), Some(FieldId::new(0)));
        assert_eq!(first.schema.id("b"), Some(FieldId::new(1)));

        let second = Connection::connect(addr).await.unwrap();
        assert_eq!(second.schema.id("b"), Some(FieldId::new(1)));
        assert_eq!(second.schema.epoch, first.schema.epoch);
    }

    /// The client's runtime has only one thread, and runs only while it
    /// waits on the server: the server's FIN arrives while it's idle at
    /// the prompt, as the blocking sleep stands in for here. `is_closed`
    /// sees it all the same, and doesn't mistake quiet for closed.
    #[tokio::test]
    async fn a_closed_connection_is_seen_without_reading() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (stream, accepted) =
            tokio::join!(TcpStream::connect(addr), listener.accept());
        let c = Connection::new(BufStream::new(stream.unwrap()));
        let (server, _) = accepted.unwrap();

        std::thread::sleep(Duration::from_millis(50));
        assert!(!c.is_closed().await, "open but quiet");

        drop(server);
        std::thread::sleep(Duration::from_millis(50));
        assert!(c.is_closed().await, "closed by the server");
    }

    /// Ids from another epoch, as after a restart, are refused; the client
    /// learns the space's again and still gets its answer.
    #[tokio::test(flavor = "multi_thread")]
    async fn stale_ids_are_learned_again() {
        let mut c = Connection::connect(server().await).await.unwrap();
        send(&mut c, "INSERT a = 1 MATCHING {id=1}").await;
        let epoch = c.schema.epoch;
        c.schema.epoch = epoch.wrapping_add(1);

        assert_eq!(send(&mut c, "MATCH {a=1}").await, "<<[\n    {id=1}\n]");
        assert_eq!(c.schema.epoch, epoch);
        assert_eq!(c.schema.id("a"), Some(FieldId::new(0)));
    }

    /// The same for an `INSERT` by id: it's resent, and stored once.
    #[tokio::test(flavor = "multi_thread")]
    async fn an_insert_with_stale_ids_is_resent() {
        let mut c = Connection::connect(server().await).await.unwrap();
        send(&mut c, "INSERT a = 1 MATCHING {id=1}").await;
        let epoch = c.schema.epoch;
        c.schema.epoch = epoch.wrapping_add(1);

        let inserted = send(&mut c, "INSERT a = 2 AND b = 'x' MATCHING {id=2}");
        assert_eq!(inserted.await, "<<inserted");
        assert_eq!(c.schema.epoch, epoch);
        assert_eq!(c.schema.id("b"), Some(FieldId::new(1)));
        assert_eq!(
            send(&mut c, "MATCH {a=2, b='x'}").await,
            "<<[\n    {id=2}\n]"
        );
    }

    /// Another space's `DESCRIBE` doesn't change the session's ids.
    #[tokio::test(flavor = "multi_thread")]
    async fn another_spaces_describe_is_not_learned() {
        let mut c = Connection::connect(server().await).await.unwrap();
        send(&mut c, "INSERT a = 1 MATCHING {id=1}").await;
        let epoch = c.schema.epoch;
        assert!(send(&mut c, "DESCRIBE other").await.starts_with("error"));
        assert_eq!(
            (c.schema.epoch, c.schema.id("a")),
            (epoch, Some(FieldId::new(0)))
        );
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
}
