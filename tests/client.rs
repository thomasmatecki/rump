//! Runs the same sessions through `rump-client` against a server, and
//! through the server's console, and checks they print the same replies.

use std::net::SocketAddr;
use std::sync::Arc;

use rump::client;
use rump::server::console;
use rump::server::network;
use rump::server::registry::Registry;
use rump::server::session::Session;

/// Sessions covering each kind of reply: inserts, matches, a schema, a
/// command the server rejects, and lines that don't parse or are skipped.
const SESSIONS: [&str; 6] = [
    "INSERT city='NYC' AND age=25 MATCHING {id=3}\n\
     INSERT city IN {'NYC', 'ATL'} AND (age=25 OR age=26) MATCHING {id=8}\n\
     INSERT city='ATL' MATCHING {id=9}\n\
     MATCH {city='NYC' age=25};\n",
    "INSERT temp=-3 MATCHING {id=-1}\n\
     INSERT temp IN {-4, 5} MATCHING {id=2}\n\
     MATCH {temp=-3};\n",
    "INSERT age>=21 MATCHING {id=1}\n\
     INSERT age>20 AND age<30 MATCHING {id=2}\n\
     INSERT NOT age>20 MATCHING {id=3}\n\
     MATCH {age=25};\n\
     MATCH {age=10 age=40};\n\
     MATCH {city='NYC'};\n",
    "MATCH nonsense\nINSERT city= MATCHING {id=1}\nMATCH {a=1}\n",
    "\n# a comment\n   \nMATCH {a=1}\n",
    "INSERT age=25 MATCHING {id=1}\n\
     INSERT age='25' OR city='NYC' MATCHING {id=2}\n\
     DESCRIBE\n\
     DESCRIBE default\n\
     DESCRIBE targeting\n",
];

/// Starts a server with spaces of its own on a free port, on a thread
/// that serves until the test process exits.
fn server() -> SocketAddr {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    listener.set_nonblocking(true).unwrap();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        runtime.block_on(async {
            let listener = tokio::net::TcpListener::from_std(listener).unwrap();
            network::serve(
                listener,
                Arc::new(Registry::default()),
                Default::default(),
            )
            .await
        })
    });
    addr
}

/// `input` through the client, against a fresh server, with each prompt
/// replaced by `> `.
fn through_client(input: &str) -> String {
    let addr = server().to_string();
    let mut output = Vec::new();
    client::run_piped(&addr, input.as_bytes(), &mut output)
        .expect("client runs");
    String::from_utf8(output)
        .unwrap()
        .replace(&format!("default@{addr}> "), "> ")
}

/// `input` through the console, on fresh spaces, with each prompt replaced
/// by `> `.
fn through_console(input: &str) -> String {
    let registry = Registry::default();
    let session = Session::new(&registry);
    let mut output = Vec::new();
    console::run(&session, input.as_bytes(), &mut output)
        .expect("console runs");
    String::from_utf8(output)
        .unwrap()
        .replace("default> ", "> ")
}

#[test]
fn the_client_prints_what_the_console_prints() {
    for input in SESSIONS {
        let printed = through_client(input);
        assert!(printed.contains("<<"), "no replies: {printed}");
        assert_eq!(printed, through_console(input), "{input}");
    }
}

#[test]
fn the_client_fails_without_a_server() {
    // Bound and dropped, so nothing listens there.
    let addr = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let error =
        client::run_piped(&addr.to_string(), &b""[..], Vec::new()).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::ConnectionRefused);
}
