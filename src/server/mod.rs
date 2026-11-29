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
use std::ops::{Deref, DerefMut};
use std::sync::{
    Arc, Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard,
    RwLockWriteGuard,
};
use std::time::{Duration, Instant};

use clap::Parser;
use clap::builder::RangedU64ValueParser;

use crate::core::logging::{self, LogFormat};
use crate::core::wire::DEFAULT_ADDR;
use crate::core::wire::frame::MAX_FRAME;
use crate::core::wire::handshake::{MIN_PROTOCOL_VERSION, PROTOCOL_VERSION};

use crate::server::network::Limits;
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

    /// The most connections open at once. At the limit, new clients wait
    /// until one closes.
    #[arg(
        long,
        value_name = "N",
        default_value_t = network::MAX_CONNECTIONS,
        value_parser = RangedU64ValueParser::<usize>::new().range(1..),
    )]
    pub max_connections: usize,

    /// Close a connection when its client sends nothing for this many
    /// seconds; 0 never does.
    #[arg(
        long,
        value_name = "SECS",
        default_value_t = network::IDLE_TIMEOUT.as_secs(),
    )]
    pub idle_timeout: u64,

    /// Close a connection when a message takes more than this many seconds
    /// to arrive, once begun, or to be sent.
    #[arg(
        long,
        value_name = "SECS",
        default_value_t = network::FRAME_DEADLINE.as_secs(),
        value_parser = RangedU64ValueParser::<u64>::new().range(1..),
    )]
    pub frame_deadline: u64,

    /// What to log: `off`, `error`, `warn`, `info`, `debug` or `trace`, or
    /// a level per module (`rump=debug,tokio=warn`). Defaults to `info`, or
    /// `warn` with `--console`, so log lines don't interleave with the
    /// prompt.
    #[arg(long, value_name = "LEVEL")]
    pub log_level: Option<String>,

    /// With the `traces` feature (a default), which of `rump`'s spans to export, in
    /// `--log-level`'s syntax. Defaults to what the logs show, so
    /// `--span-level debug` exports the per-command spans while logging
    /// only `info`.
    #[arg(long, value_name = "LEVEL")]
    pub span_level: Option<String>,

    /// How log lines look. Logs always go to stderr.
    #[arg(long, value_enum, default_value_t)]
    pub log_format: LogFormat,

    /// Write log lines to stdout as well as stderr.
    #[arg(long)]
    pub log_stdout: bool,

    /// The longest request a client may send, in bytes, up to the default
    /// of 16 MiB. A connection that announces a longer one is closed.
    #[arg(long, value_name = "BYTES", default_value_t = MAX_FRAME, value_parser = parse_max_frame)]
    pub max_frame: usize,
}

impl Args {
    /// The network server's limits, as the options set them.
    pub fn limits(&self) -> Limits {
        Limits {
            max_connections: self.max_connections,
            idle_timeout: (self.idle_timeout > 0)
                .then(|| Duration::from_secs(self.idle_timeout)),
            frame_deadline: Duration::from_secs(self.frame_deadline),
            max_frame: self.max_frame,
        }
    }
}

/// One [`Registry`] of spaces for the life of the process, whichever mode
/// serves it. The console is one session, on
/// [`DEFAULT_SPACE`](session::DEFAULT_SPACE).
pub fn run(args: Args) -> io::Result<()> {
    println!(
        "
 ██████╗ ██╗   ██╗███╗   ███╗██████╗
 ██╔══██╗██║   ██║████╗ ████║██╔══██╗
 ██████╔╝██║   ██║██╔████╔██║██████╔╝
 ██╔══██╗██║   ██║██║╚██╔╝██║██╔═══╝
 ██║  ██║╚██████╔╝██║ ╚═╝ ██║██║
 ╚═╝  ╚═╝ ╚═════╝ ╚═╝     ╚═╝╚═╝
    "
    );

    let default_level = if args.console { "warn" } else { "info" };
    let _logging = logging::init(
        args.log_level.as_deref(),
        default_level,
        args.log_format,
        args.log_stdout,
        true,
        args.span_level.as_deref(),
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
        let limits = args.limits();
        return runtime.block_on(async {
            let listener = tokio::net::TcpListener::bind(&args.addr).await?;
            tracing::info!(
                addr = %listener.local_addr()?,
                workers = runtime_workers(),
                max_frame = limits.max_frame,
                max_connections = limits.max_connections,
                idle_timeout = ?limits.idle_timeout,
                frame_deadline = ?limits.frame_deadline,
                "listening"
            );
            network::serve(listener, registry, limits).await
        });
    }
    let session = Session::new(&registry);
    if io::stdin().is_terminal() {
        console::run_interactive(&session, args.console_history)
    } else {
        console::run(&session, io::stdin().lock(), io::stdout().lock())
    }
}

/// Parses `--max-frame`: a length frames can't exceed anyway.
fn parse_max_frame(arg: &str) -> Result<usize, String> {
    match arg.parse::<usize>().map_err(|e| e.to_string())? {
        max if max > MAX_FRAME => Err(format!("over {MAX_FRAME}")),
        max => Ok(max),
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

/// Takes `lock`'s read lock as [`read`] does, logging at `trace` when it's
/// taken and released: see [`Traced`]. `name` says which lock it is.
fn read_traced<'a, T>(
    lock: &'a RwLock<T>,
    name: &'static str,
) -> Traced<RwLockReadGuard<'a, T>> {
    Traced::take(name, "read", || read(lock))
}

/// Takes `lock`'s write lock as [`write`] does, logging at `trace` when
/// it's taken and released: see [`Traced`].
fn write_traced<'a, T>(
    lock: &'a RwLock<T>,
    name: &'static str,
) -> Traced<RwLockWriteGuard<'a, T>> {
    Traced::take(name, "write", || write(lock))
}

/// A lock guard that logs a `trace` event when its lock is taken, with how
/// long it waited, and another when the guard drops and releases it, with
/// how long it was held. The drop is the release wherever it happens: at
/// the end of a scope, at a `drop`, or on an early return.
///
/// Times only when `trace` is enabled here, so the guard costs a check of
/// that and nothing else when it isn't.
struct Traced<G> {
    guard: G,
    lock: &'static str,
    mode: &'static str,
    /// When the lock was taken, if `trace` is enabled.
    taken: Option<Instant>,
}

impl<G> Traced<G> {
    fn take(
        lock: &'static str,
        mode: &'static str,
        take: impl FnOnce() -> G,
    ) -> Self {
        if !tracing::enabled!(tracing::Level::TRACE) {
            return Traced {
                guard: take(),
                lock,
                mode,
                taken: None,
            };
        }
        let asked = Instant::now();
        let guard = take();
        let taken = Instant::now();
        tracing::trace!(lock, mode, waited = ?taken - asked, "lock taken");
        Traced {
            guard,
            lock,
            mode,
            taken: Some(taken),
        }
    }
}

impl<G> Drop for Traced<G> {
    fn drop(&mut self) {
        if let Some(taken) = self.taken {
            let (lock, mode) = (self.lock, self.mode);
            tracing::trace!(lock, mode, held = ?taken.elapsed(), "lock released");
        }
    }
}

impl<G: Deref> Deref for Traced<G> {
    type Target = G::Target;

    fn deref(&self) -> &G::Target {
        &self.guard
    }
}

impl<G: DerefMut> DerefMut for Traced<G> {
    fn deref_mut(&mut self) -> &mut G::Target {
        &mut self.guard
    }
}

/// Locks `mutex`, even if a holder panicked.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
