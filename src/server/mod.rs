//! Owns the index and executes commands against it, either from a
//! [`console`] on the terminal or over the [`network`].

pub mod console;
pub mod engine;
pub mod network;
pub mod registry;
pub mod reply;
pub mod session;
pub mod space;

use std::io::{self, IsTerminal};
use std::sync::{
    Arc, Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard,
    RwLockWriteGuard,
};

use clap::Parser;

use crate::core::logging::{self, LogFormat};
use crate::core::wire::DEFAULT_ADDR;
use crate::core::wire::frame::MAX_FRAME;
use crate::core::wire::handshake::{MIN_PROTOCOL_VERSION, PROTOCOL_VERSION};

use crate::server::registry::Registry;
use crate::server::session::Session;

/// RUMP is a boolean expression index: a queryable map from boolean
/// expressions to documents.
#[derive(Debug, Parser)]
#[command(name = "rump-server", version)]
pub struct Args {
    /// Read commands from the terminal instead of a network socket.
    #[arg(long)]
    pub console: bool,

    /// Keep the console's lines in `~/.rump_history`, so up-arrow recalls
    /// them in later runs. Without it, only this run's lines are recalled.
    #[arg(long, requires = "console")]
    pub console_history: bool,

    /// The address to listen on.
    #[arg(long, default_value = DEFAULT_ADDR)]
    pub addr: String,

    /// What to log: `off`, `error`, `warn`, `info`, `debug` or `trace`, or
    /// a level per module (`rump=debug,tokio=warn`). Defaults to `info`, or
    /// `warn` with `--console`, so log lines don't interleave with the
    /// prompt.
    #[arg(long, value_name = "LEVEL")]
    pub log_level: Option<String>,

    /// How log lines look. Logs always go to stderr.
    #[arg(long, value_enum, default_value_t)]
    pub log_format: LogFormat,

    /// Write log lines to stdout as well as stderr.
    #[arg(long)]
    pub log_stdout: bool,
}

/// One [`Registry`] of spaces for the life of the process, whichever mode
/// serves it. The console is one session, on
/// [`DEFAULT_SPACE`](session::DEFAULT_SPACE).
pub fn run(args: Args) -> io::Result<()> {
    let default_level = if args.console { "warn" } else { "info" };
    logging::init(
        args.log_level.as_deref(),
        default_level,
        args.log_format,
        args.log_stdout,
    )?;
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        build = if cfg!(debug_assertions) { "debug" } else { "release" },
        protocol = %format_args!("{MIN_PROTOCOL_VERSION}-{PROTOCOL_VERSION}"),
        "starting"
    );
    let registry = Arc::new(Registry::default());
    // Opened now rather than by the first session, so the log says at
    // startup which space sessions start in.
    registry.open(session::DEFAULT_SPACE);

    if !args.console {
        // A thread per core, each running connections' tasks.
        let runtime = tokio::runtime::Runtime::new()?;
        return runtime.block_on(async {
            let listener = tokio::net::TcpListener::bind(&args.addr).await?;
            tracing::info!(
                addr = %listener.local_addr()?,
                workers = runtime_workers(),
                max_frame = MAX_FRAME,
                "listening"
            );
            network::serve(listener, registry).await
        });
    }
    let session = Session::new(&registry);
    if io::stdin().is_terminal() {
        console::run_interactive(&session, args.console_history)
    } else {
        console::run(&session, io::stdin().lock(), io::stdout().lock())
    }
}

/// How many worker threads the current tokio runtime runs tasks on.
fn runtime_workers() -> usize {
    tokio::runtime::Handle::current().metrics().num_workers()
}

// The server's locks ignore poisoning: a command that panics leaves what it
// guards as it was at the panic, possibly half-updated, and later commands use
// it anyway rather than failing every one after it.

/// Takes `lock`'s read lock, even if a holder of the write lock panicked.
fn read<T>(lock: &RwLock<T>) -> RwLockReadGuard<'_, T> {
    lock.read().unwrap_or_else(PoisonError::into_inner)
}

/// Takes `lock`'s write lock, even if a holder panicked.
fn write<T>(lock: &RwLock<T>) -> RwLockWriteGuard<'_, T> {
    lock.write().unwrap_or_else(PoisonError::into_inner)
}

/// Locks `mutex`, even if a holder panicked.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
