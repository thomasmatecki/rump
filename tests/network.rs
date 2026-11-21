//! A server and clients over TCP on localhost, as `rump-server` and
//! `rump-client` run.

use std::net::SocketAddr;
use std::sync::Arc;

use rump::client::{Connection, Printed};
use rump::core::commands::grammar::CommandParser;
use rump::core::wire::Reason;
use rump::server::network;
use rump::server::registry::Registry;
use tokio::net::TcpListener;

/// Starts a server on a free port and returns its address.
async fn server() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let registry = Arc::new(Registry::default());
    tokio::spawn(network::serve(listener, registry));
    addr
}

/// Sends `text` and prints the reply as the client does.
async fn send(connection: &mut Connection, text: &str) -> String {
    let command = CommandParser::new().parse_str(text).unwrap();
    let response = connection.request(&command).await.unwrap();
    Printed(response).to_string()
}

#[tokio::test(flavor = "multi_thread")]
async fn commands_run_over_tcp() {
    let mut c = Connection::connect(server().await).await.unwrap();
    assert_eq!(c.version, 1);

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
    let response = c.request(&command).await.unwrap();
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
