//! Connects to a server and sends it commands: each line of input is parsed
//! here, sent as a FlatBuffers request, and the reply printed as the
//! server's console prints it. Input goes through
//! [`core::repl`](crate::core::repl), as the console's does, so a terminal
//! gets the same line editing, history, hints, completion and continuation
//! lines.

use std::fmt;
use std::io::{self, BufRead, IsTerminal, Write};

use clap::Parser;
use tokio::io::{AsyncRead, AsyncWrite, BufStream};
use tokio::net::{TcpStream, ToSocketAddrs};
use tokio::runtime::Runtime;

use crate::core::commands::Command;
use crate::core::document::write_documents;
use crate::core::logging::{self, LogFormat};
use crate::core::repl::{self, Shell};
use crate::core::value::ValueRef;
use crate::core::wire::frame::{
    read_frame, read_preamble, write_frame, write_preamble,
};
use crate::core::wire::handshake::{PROTOCOL_VERSION, encode_hello};
use crate::core::wire::{self, DEFAULT_ADDR, root_as_response};

/// How the client names itself in `Hello`.
pub const CLIENT: &str = concat!("rump ", env!("CARGO_PKG_VERSION"));

/// Sends commands to a rump server.
#[derive(Debug, Parser)]
#[command(name = "rump-client", version)]
pub struct Args {
    /// The server's address.
    #[arg(long, default_value = DEFAULT_ADDR)]
    pub addr: String,
}

/// Connects to the server at `args.addr` and sends it each command read
/// from stdin, printing each reply, until end of input: through a line
/// editor on a terminal, one command per line when piped. A line that
/// doesn't parse prints its error and isn't sent. The prompt names the
/// server.
pub fn run(args: Args) -> io::Result<()> {
    // Warnings only, e.g. that history wasn't saved: the client has no
    // events of its own yet, so it takes no logging flags. `RUST_LOG`
    // still applies.
    logging::init(None, "warn", LogFormat::Text, false)?;
    if !io::stdin().is_terminal() {
        return run_piped(&args.addr, io::stdin().lock(), io::stdout().lock());
    }
    repl::run_interactive(&mut Client::connect(&args.addr)?, true)
}

/// Like [`run`] on piped input: sends each command read from `input` to
/// the server at `addr`, printing each reply to `output`, as `rump-client`
/// does with stdin and stdout.
pub fn run_piped(
    addr: &str,
    input: impl BufRead,
    output: impl Write,
) -> io::Result<()> {
    repl::run(&mut Client::connect(addr)?, input, output)
}

/// `<space>@<addr>> `, so the user can see which space and server their
/// commands go to, as the console's `<space>> ` does; `<addr>> ` from a
/// server that doesn't say its space.
fn prompt(space: Option<&str>, addr: &str) -> String {
    match space {
        Some(space) => format!("{space}@{addr}> "),
        None => format!("{addr}> "),
    }
}

/// The REPL's side of a connection: sends each command and prints the
/// reply.
struct Client {
    /// One thread: the prompt waits on the user, then on one reply at a
    /// time.
    runtime: Runtime,
    connection: Connection,
    addr: String,
}

impl Client {
    /// Connects to `addr`.
    fn connect(addr: &str) -> io::Result<Self> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let connection = runtime.block_on(Connection::connect(addr))?;
        Ok(Client {
            runtime,
            connection,
            addr: addr.to_owned(),
        })
    }
}

impl Shell for Client {
    /// Reads the connection's space each time, so it follows the session.
    fn prompt(&self) -> String {
        prompt(self.connection.space.as_deref(), &self.addr)
    }

    /// Sends `command` and prints the reply.
    fn execute<W: Write>(
        &mut self,
        command: Command<'_>,
        output: &mut W,
    ) -> io::Result<()> {
        let response =
            self.runtime.block_on(self.connection.request(&command))?;
        writeln!(output, "{}", Printed(response))
    }
}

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
        if !read_frame(stream, &mut self.buf).await? {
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
    /// the connection's buffer until the next request.
    pub async fn request(
        &mut self,
        command: &Command<'_>,
    ) -> io::Result<wire::Response<'_>> {
        write_frame(&mut self.stream, &wire::encode(command)).await?;
        if !read_frame(&mut self.stream, &mut self.buf).await? {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        root_as_response(&self.buf).map_err(invalid)
    }
}

fn invalid(message: impl ToString) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}

/// A reply as the server's console prints it: `<<inserted`, the documents,
/// the schema, or `error: …`.
pub struct Printed<'a>(pub wire::Response<'a>);

impl fmt::Display for Printed<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let response = self.0;
        if response.reply_as_inserted().is_some() {
            f.write_str("<<inserted")
        } else if let Some(documents) = response.reply_as_documents() {
            write_documents(
                f,
                documents.documents().iter().map(PrintedDocument),
            )
        } else if let Some(described) = response.reply_as_described() {
            writeln!(f, "<<{{")?;
            writeln!(f, "    fields={{")?;
            for a in described.attributes() {
                let ty = match a.kind() {
                    wire::AttributeType::Integer => "integer",
                    _ => "string",
                };
                writeln!(f, "        {}=({ty})", a.name())?;
            }
            writeln!(f, "    }}")?;
            write!(f, "}}")
        } else if let Some(failed) = response.reply_as_failed() {
            write!(f, "error: {}", failed.message())
        } else {
            write!(f, "error: unexpected reply {:?}", response.reply_type())
        }
    }
}

/// `{k=v, …}`, as a stored document prints.
struct PrintedDocument<'a>(wire::Document<'a>);

impl fmt::Display for PrintedDocument<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{{")?;
        for (i, field) in self.0.fields().into_iter().flatten().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            let value = match (field.int(), field.string()) {
                (Some(i), _) => ValueRef::Integer(i),
                (_, Some(s)) => ValueRef::String(s),
                _ => return write!(f, "{}=?", field.key()),
            };
            write!(f, "{}={value}", field.key())?;
        }
        write!(f, "}}")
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
            network::handshake(&mut s, &mut buf, &mut fbb, "default"),
            client(&mut c)
        )
    }

    /// The reason of the `Failed` the server answers `hello` with.
    async fn refused(c: &mut DuplexStream, hello: &[u8]) -> Reason {
        write_preamble(c).await.unwrap();
        read_preamble(c).await.unwrap();
        write_frame(c, hello).await.unwrap();
        let mut buf = Vec::new();
        read_frame(c, &mut buf).await.unwrap();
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
            read_frame(&mut s, &mut Vec::new()).await.unwrap();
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

    #[test]
    fn the_prompt_names_the_space_when_known() {
        assert_eq!(prompt(Some("default"), "h:1"), "default@h:1> ");
        assert_eq!(prompt(None, "h:1"), "h:1> ");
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
}
