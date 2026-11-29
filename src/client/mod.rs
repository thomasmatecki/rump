//! Connects to a server and sends it commands: each line of input is parsed
//! here, sent as a FlatBuffers request, and the reply printed as the
//! server's console prints it. Input goes through
//! [`core::repl`](crate::core::repl), as the console's does, so a terminal
//! gets the same line editing, history, hints, completion and continuation
//! lines.
//!
//! A `Client` is the REPL's [`Shell`](crate::core::repl::Shell): it sends
//! each command over a [`Connection`], and prints each reply as
//! [`Printed`].

mod connection;
mod printed;
mod schema;
mod shell;

use std::io::{self, BufRead, IsTerminal, Write};

use clap::Parser;

use crate::core::logging::{self, LogFormat};
use crate::core::repl;
use crate::core::wire::DEFAULT_ADDR;

pub use connection::Connection;
pub use printed::Printed;
use shell::Client;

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

/// Connects to the server at `args.addr` and sends it each command read from
/// stdin, printing each reply, until end of input: through a line editor on a
/// terminal, one command per line when piped. A line that doesn't parse prints
/// its error and isn't sent. The prompt names the server.
pub fn run(args: Args) -> io::Result<()> {
    // Warnings only, e.g. that history wasn't saved: the client has no
    // events of its own yet, so it takes no logging flags. `RUST_LOG`
    // still applies.
    let _logging =
        logging::init(None, "warn", LogFormat::Text, false, false, None)?;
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

fn invalid(message: impl ToString) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prompt_names_the_space_when_known() {
        assert_eq!(prompt(Some("default"), "h:1"), "default@h:1> ");
        assert_eq!(prompt(None, "h:1"), "h:1> ");
    }
}
