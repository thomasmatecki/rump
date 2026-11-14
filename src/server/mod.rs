//! Owns the index and executes commands against it, either from a
//! [`console`] on the terminal or over the [`network`].

pub mod console;
pub mod engine;
pub mod network;
pub mod session;
pub mod space;

use std::io::{self, IsTerminal};
use std::sync::RwLock;

use clap::Parser;

use crate::server::engine::DnfEngine;
use crate::server::session::{DEFAULT_SPACE, Session};
use crate::server::space::Space;

/// RUMP is a boolean expression database: a queryable map from boolean
/// expressions to documents.
#[derive(Debug, Parser)]
#[command(name = "rump-server", version)]
pub struct Args {
    /// Read commands from the terminal instead of a network socket.
    #[arg(long)]
    pub console: bool,
}

/// One engine, a [`DnfEngine`], for the life of the process, whichever mode
/// serves it. Its spaces share it; for now there is one, `default`.
pub fn run(args: Args) -> io::Result<()> {
    let engine = RwLock::new(DnfEngine::new());
    let space = Space::new(DEFAULT_SPACE, &engine);
    let session = Session::new(&space);

    if args.console && io::stdin().is_terminal() {
        console::run_interactive(&session)
    } else if args.console {
        console::run(&session, io::stdin().lock(), io::stdout().lock())
    } else {
        network::serve(&engine)
    }
}
