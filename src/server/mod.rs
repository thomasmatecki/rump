//! Owns the index and executes commands against it, either from a
//! [`console`] on the terminal or over the [`network`].

pub mod console;
pub mod engine;
pub mod network;

use std::io::{self, IsTerminal};

use clap::Parser;

use crate::server::engine::DnfEngine;

/// RUMP is a boolean expression database: a queryable map from boolean
/// expressions to documents.
#[derive(Debug, Parser)]
#[command(name = "rump-server", version)]
pub struct Args {
    /// Read commands from the terminal instead of a network socket.
    #[arg(long)]
    pub console: bool,
}

/// One engine for the life of the process, whichever mode serves it.
pub fn run(args: Args) -> io::Result<()> {
    let mut engine = DnfEngine::new();

    if args.console && io::stdin().is_terminal() {
        console::run_interactive(&mut engine)
    } else if args.console {
        console::run(&mut engine, io::stdin().lock(), io::stdout().lock())
    } else {
        network::serve(&mut engine)
    }
}
