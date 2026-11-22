//! Diagnostics for the server and the client, through `tracing`.
//!
//! The library only emits events and spans; each binary calls [`init`] once
//! to choose what's shown and how. Logs go to stderr, always: stdout is for
//! replies, which the console and the client print and a script may pipe.
//! `--log-stdout` copies them to stdout as well, e.g. for a tool that only
//! shows stdout.
//!
//! What's shown is, in order of precedence: `--log-level`, then `RUST_LOG`,
//! then the binary's default. Each takes `RUST_LOG`'s syntax, from a level
//! (`debug`) to per-module directives (`rump=debug,tokio=warn`).
//!
//! With the `profiling` feature, `init` can also export spans and CPU
//! profiles: see [`telemetry`](super::telemetry).

use std::io::{self, IsTerminal};

use tracing_subscriber::fmt::writer::{BoxMakeWriter, MakeWriterExt};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, Layer};

#[cfg(feature = "profiling")]
use super::telemetry::Telemetry;

/// How log lines look.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum LogFormat {
    /// One readable line per event, colored when stderr is a terminal.
    #[default]
    Text,
    /// One JSON object per event, with its spans' fields, for log
    /// collectors.
    Json,
}

/// Keeps what [`init`] started running for as long as it's held: with the
/// `profiling` feature, the span and profile exporters, which flush when
/// it drops.
#[must_use]
pub struct Guard {
    #[cfg(feature = "profiling")]
    _telemetry: Option<Telemetry>,
}

/// Installs the process's logger, writing to stderr in `format`, and to
/// stdout too if `stdout`. `level` is the `--log-level` option, if given;
/// `default` applies when neither it nor `RUST_LOG` is set. Fails if a
/// directive doesn't parse.
///
/// With `telemetry` and the `profiling` feature, also starts the span and
/// profile exporters whose endpoints are set, for the life of the guard.
/// Their spans are `rump`'s down to `debug`, whatever the logs show.
pub fn init(
    level: Option<&str>,
    default: &str,
    format: LogFormat,
    stdout: bool,
    telemetry: bool,
) -> io::Result<Guard> {
    let (filter, from) =
        filter(level, std::env::var("RUST_LOG").ok(), default)?;
    let directives = filter.to_string();
    let (writer, ansi) = if stdout {
        (
            BoxMakeWriter::new(io::stderr.and(io::stdout)),
            io::stderr().is_terminal() && io::stdout().is_terminal(),
        )
    } else {
        (BoxMakeWriter::new(io::stderr), io::stderr().is_terminal())
    };
    let fmt = tracing_subscriber::fmt::layer()
        .with_writer(writer)
        // Colors only for a person: not in a file or a pipe.
        .with_ansi(ansi);
    let fmt = match format {
        LogFormat::Text => fmt.compact().boxed(),
        LogFormat::Json => fmt.json().boxed(),
    };
    let registry = tracing_subscriber::registry().with(fmt.with_filter(filter));

    #[cfg(feature = "profiling")]
    let (telemetry, registry) = {
        use tracing_subscriber::filter::Targets;
        let (telemetry, layer) = if telemetry {
            let (telemetry, layer) = Telemetry::start()?;
            (Some(telemetry), layer)
        } else {
            (None, None)
        };
        let spans = Targets::new().with_target("rump", tracing::Level::DEBUG);
        (telemetry, registry.with(layer.with_filter(spans)))
    };
    #[cfg(not(feature = "profiling"))]
    let _ = telemetry;

    registry.try_init().map_err(io::Error::other)?;
    tracing::info!(filter = %directives, from, "logging");
    Ok(Guard {
        #[cfg(feature = "profiling")]
        _telemetry: telemetry,
    })
}

/// The directives in force, `level`, else `env`, else `default`, and which
/// of those they came from: `--log-level`, `RUST_LOG` or `default`.
fn filter(
    level: Option<&str>,
    env: Option<String>,
    default: &str,
) -> io::Result<(EnvFilter, &'static str)> {
    let (directives, from) = match (level, &env) {
        (Some(level), _) => (level, "--log-level"),
        (None, Some(env)) if !env.is_empty() => (env.as_str(), "RUST_LOG"),
        _ => (default, "default"),
    };
    let filter = EnvFilter::try_new(directives).map_err(|e| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("invalid log level {directives:?}: {e}"),
        )
    })?;
    Ok((filter, from))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(level: Option<&str>, env: Option<&str>) -> String {
        let (filter, from) =
            filter(level, env.map(String::from), "info").unwrap();
        format!("{filter} from {from}")
    }

    #[test]
    fn the_option_wins_then_the_environment_then_the_default() {
        assert_eq!(
            shown(Some("debug"), Some("trace")),
            "debug from --log-level"
        );
        assert_eq!(shown(None, Some("rump=trace")), "rump=trace from RUST_LOG");
        assert_eq!(shown(None, Some("")), "info from default");
        assert_eq!(shown(None, None), "info from default");
    }

    #[test]
    fn a_bad_directive_is_an_error() {
        let error = filter(Some("rump=loud"), None, "info").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }
}
