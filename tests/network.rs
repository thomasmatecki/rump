//! A server and clients over TCP on localhost, as `rump-server` and
//! `rump-client` run.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use rump::client::{Connection, Printed};
use rump::core::commands::grammar::CommandParser;
use rump::core::wire::Reason;
use rump::core::wire::frame::{
    MAX_FRAME, read_frame, read_preamble, write_frame, write_preamble,
};
use rump::core::wire::handshake::{PROTOCOL_VERSION, encode_hello};
use rump::server::network::{self, Limits};
use rump::server::registry::Registry;
use tokio::io::{AsyncWriteExt, BufStream};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::{sleep, timeout};

/// Starts a server on a free port and returns its address.
async fn server() -> SocketAddr {
    server_with(Limits::default()).await
}

/// Starts a server within `limits` on a free port and returns its address.
async fn server_with(limits: Limits) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let registry = Arc::new(Registry::default());
    tokio::spawn(network::serve(listener, registry, limits));
    addr
}

/// Sends `text` and prints the reply as the client does.
async fn send(connection: &mut Connection, text: &str) -> String {
    let command = CommandParser::new().parse_str(text).unwrap();
    let response = connection.request(command).await.unwrap();
    Printed(response).to_string()
}

#[tokio::test(flavor = "multi_thread")]
async fn commands_run_over_tcp() {
    let mut c = Connection::connect(server().await).await.unwrap();
    assert_eq!(c.version, PROTOCOL_VERSION);

    assert_eq!(
        send(
            &mut c,
            "INSERT city = 'NYC' AND age > 20 MATCHING {id=1, name='a'}"
        )
        .await,
        "<<inserted"
    );
    assert_eq!(
        send(&mut c, "MATCH {city='NYC', age=30}").await,
        "<<[\n    {id=1, name='a'}\n]"
    );
    assert_eq!(send(&mut c, "MATCH {city='NYC', age=3}").await, "<<[\n]");
    assert_eq!(
        send(&mut c, "DESCRIBE").await,
        "<<{\n    fields={\n        age=(integer)\n        city=(string)\n    }\n}"
    );
    assert_eq!(
        send(&mut c, "INSERT age = 'x' MATCHING {}").await,
        "error: attribute age is integer, not string"
    );
}

/// Boolean fields over the wire: a bare field is `= TRUE`, `NOT` excludes
/// `TRUE`, and a schema reports booleans as such.
#[tokio::test(flavor = "multi_thread")]
async fn booleans_run_over_tcp() {
    let mut c = Connection::connect(server().await).await.unwrap();
    for (expr, id) in [
        ("done AND NOT late", 1),
        ("done = FALSE", 2),
        ("NOT done", 3),
    ] {
        let insert = format!("INSERT {expr} MATCHING {{id={id}, ok=TRUE}}");
        assert_eq!(send(&mut c, &insert).await, "<<inserted");
    }
    let found = |ids: &[i64]| {
        let docs: Vec<String> = ids
            .iter()
            .map(|id| format!("    {{id={id}, ok=TRUE}}\n"))
            .collect();
        format!("<<[\n{}]", docs.concat())
    };
    assert_eq!(send(&mut c, "MATCH {done=TRUE}").await, found(&[1]));
    assert_eq!(
        send(&mut c, "MATCH {done=TRUE, late=TRUE}").await,
        found(&[])
    );
    assert_eq!(send(&mut c, "MATCH {done=FALSE}").await, found(&[2, 3]));
    assert_eq!(send(&mut c, "MATCH {}").await, found(&[3]));
    assert_eq!(
        send(&mut c, "DESCRIBE").await,
        "<<{\n    fields={\n        done=(boolean)\n        late=(boolean)\n    }\n}"
    );
    assert_eq!(
        send(&mut c, "INSERT done = 1 MATCHING {}").await,
        "error: attribute done is boolean, not integer"
    );
}

/// The client prints `DESCRIBE` by name, as the console does, though the
/// server sends attributes in the order their ids were given.
#[tokio::test(flavor = "multi_thread")]
async fn describe_prints_by_name() {
    let mut c = Connection::connect(server().await).await.unwrap();
    send(&mut c, "INSERT zone = 1 MATCHING {}").await;
    send(&mut c, "INSERT area = 'x' MATCHING {}").await;
    assert_eq!(
        send(&mut c, "DESCRIBE").await,
        "<<{\n    fields={\n        area=(string)\n        zone=(integer)\n    }\n}"
    );
}

/// Connections share the server's spaces, each on its own task.
#[tokio::test(flavor = "multi_thread")]
async fn connections_share_spaces() {
    let addr = server().await;
    let mut clients = Vec::new();
    for i in 0..8 {
        clients.push(tokio::spawn(async move {
            let mut c = Connection::connect(addr).await.unwrap();
            let insert = format!("INSERT n = {i} MATCHING {{id={i}}}");
            send(&mut c, &insert).await
        }));
    }
    for client in clients {
        assert_eq!(client.await.unwrap(), "<<inserted");
    }

    let mut c = Connection::connect(addr).await.unwrap();
    assert_eq!(send(&mut c, "MATCH {n=5}").await, "<<[\n    {id=5}\n]");
}

/// An expression nested far past the limit gets a `Failed` reply rather than
/// overflowing a worker's stack, and the server goes on serving.
#[tokio::test(flavor = "multi_thread")]
async fn a_deeply_nested_insert_is_rejected() {
    let mut c = Connection::connect(server().await).await.unwrap();
    let levels = 100_000;
    let text = format!(
        "INSERT {}a = 1{} MATCHING {{id=1}}",
        "a = 1 AND (".repeat(levels),
        ")".repeat(levels)
    );
    let command = CommandParser::new().parse_str(&text).unwrap();
    let response = c.request(command).await.unwrap();
    let failed = response.reply_as_failed().unwrap();
    assert_eq!(failed.reason(), Reason::InvalidExpression);
    assert_eq!(
        failed.message(),
        "expression nests more than 256 levels deep"
    );

    assert_eq!(
        send(&mut c, "INSERT a = 1 MATCHING {id=2}").await,
        "<<inserted"
    );
    assert_eq!(send(&mut c, "MATCH {a=1}").await, "<<[\n    {id=2}\n]");
}

/// At the limit, a new client waits in the backlog until a connection closes.
#[tokio::test(flavor = "multi_thread")]
async fn connections_over_the_limit_wait_for_one_to_close() {
    let addr = server_with(Limits {
        max_connections: 2,
        ..Limits::default()
    })
    .await;
    let first = Connection::connect(addr).await.unwrap();
    let _second = Connection::connect(addr).await.unwrap();

    let mut third = tokio::spawn(Connection::connect(addr));
    let waited = timeout(Duration::from_millis(300), &mut third).await;
    assert!(waited.is_err(), "the third connection opened at the limit");

    drop(first);
    let mut third = timeout(Duration::from_secs(10), third)
        .await
        .expect("the third connection opens once the first closes")
        .unwrap()
        .unwrap();
    assert_eq!(
        send(&mut third, "DESCRIBE").await,
        "<<{\n    fields={\n    }\n}"
    );
}

/// An idle client is closed; one that keeps sending isn't.
#[tokio::test(flavor = "multi_thread")]
async fn idle_connections_are_closed() {
    let idle_timeout = Duration::from_millis(300);
    let addr = server_with(Limits {
        idle_timeout: Some(idle_timeout),
        ..Limits::default()
    })
    .await;
    let mut idle = Connection::connect(addr).await.unwrap();
    let mut active = Connection::connect(addr).await.unwrap();

    let started = Instant::now();
    while started.elapsed() < idle_timeout * 4 {
        send(&mut active, "DESCRIBE").await;
        sleep(idle_timeout / 10).await;
    }

    let command = CommandParser::new().parse_str("DESCRIBE").unwrap();
    assert!(idle.request(command.clone()).await.is_err());
    assert!(active.request(command).await.is_ok());
}

/// A client that starts a frame and doesn't finish it is closed once the
/// deadline passes.
#[tokio::test(flavor = "multi_thread")]
async fn a_stalled_frame_is_closed_after_the_deadline() {
    let frame_deadline = Duration::from_millis(200);
    let addr = server_with(Limits {
        frame_deadline,
        ..Limits::default()
    })
    .await;
    let mut stream = BufStream::new(TcpStream::connect(addr).await.unwrap());
    let mut buf = Vec::new();
    // The client's side of the handshake, by hand: `Connection` keeps its
    // stream to itself.
    write_preamble(&mut stream).await.unwrap();
    read_preamble(&mut stream).await.unwrap();
    write_frame(&mut stream, &encode_hello(PROTOCOL_VERSION, "test"))
        .await
        .unwrap();
    assert!(read_frame(&mut stream, &mut buf, MAX_FRAME).await.unwrap());

    // A length prefix, and none of the 100 bytes it announces.
    stream.write_all(&100u32.to_le_bytes()).await.unwrap();
    stream.flush().await.unwrap();
    let started = Instant::now();
    let closed = timeout(
        Duration::from_secs(10),
        read_frame(&mut stream, &mut buf, MAX_FRAME),
    )
    .await
    .expect("the server closes the connection");
    assert!(!closed.unwrap_or(false), "the server replied");
    assert!(started.elapsed() >= frame_deadline);
}

/// A request over the server's `--max-frame` closes the connection.
#[tokio::test(flavor = "multi_thread")]
async fn a_request_over_max_frame_is_refused() {
    let addr = server_with(Limits {
        max_frame: 256,
        ..Limits::default()
    })
    .await;
    let mut c = Connection::connect(addr).await.unwrap();
    assert_eq!(send(&mut c, "MATCH {n=1}").await, "<<[\n]");

    let long = format!("MATCH {{s='{}'}}", "x".repeat(256));
    let command = CommandParser::new().parse_str(&long).unwrap();
    assert!(c.request(command).await.is_err());
}
