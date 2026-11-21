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

use std::io::{self, IsTerminal};

use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::writer::{BoxMakeWriter, MakeWriterExt};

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

/// Installs the process's logger, writing to stderr in `format`, and to
/// stdout too if `stdout`. `level` is the `--log-level` option, if given;
/// `default` applies when neither it nor `RUST_LOG` is set. Fails if a
/// directive doesn't parse.
pub fn init(
    level: Option<&str>,
    default: &str,
    format: LogFormat,
    stdout: bool,
) -> io::Result<()> {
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
    let builder = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(writer)
        // Colors only for a person: not in a file or a pipe.
        .with_ansi(ansi);
    let installed = match format {
        LogFormat::Text => builder.compact().try_init(),
        LogFormat::Json => builder.json().try_init(),
    };
    installed.map_err(io::Error::other)?;
    tracing::info!(filter = %directives, from, "logging");
    Ok(())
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
