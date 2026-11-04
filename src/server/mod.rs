//! Owns the index and executes commands against it, either from a
//! [`console`] on the terminal or over the [`network`].

pub mod console;
pub mod engine;
pub mod network;

use std::io::{self, IsTerminal};

use clap::Parser;

/// RUMP is a boolean expression database: a queryable map from boolean
/// expressions to documents.
#[derive(Debug, Parser)]
#[command(name = "rump-server", version)]
pub struct Args {
    /// Read commands from the terminal instead of a network socket.
    #[arg(long)]
    pub console: bool,
}

pub fn run(args: Args) -> io::Result<()> {
    if args.console && io::stdin().is_terminal() {
        console::run_interactive()
    } else if args.console {
        console::run(io::stdin().lock(), io::stdout().lock())
    } else {
        network::serve()
    }
}
