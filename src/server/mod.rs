//! Owns the index and executes commands against it, either from a
//! [`console`] on the terminal or over the [`network`].

pub mod console;
pub mod engine;
pub mod network;
pub mod registry;
pub mod session;
pub mod space;

use std::io::{self, IsTerminal};

use clap::Parser;

use crate::server::registry::Registry;
use crate::server::session::{DEFAULT_SPACE, Session};

/// RUMP is a boolean expression database: a queryable map from boolean
/// expressions to documents.
#[derive(Debug, Parser)]
#[command(name = "rump-server", version)]
pub struct Args {
    /// Read commands from the terminal instead of a network socket.
    #[arg(long)]
    pub console: bool,
}

/// One [`Registry`] of spaces for the life of the process, whichever mode
/// serves it. The console is one session, on [`DEFAULT_SPACE`].
pub fn run(args: Args) -> io::Result<()> {
    let registry = Registry::default();

    if !args.console {
        return network::serve(&registry);
    }
    let session = Session::new(registry.open(DEFAULT_SPACE));
    if io::stdin().is_terminal() {
        console::run_interactive(&session)
    } else {
        console::run(&session, io::stdin().lock(), io::stdout().lock())
    }
}
