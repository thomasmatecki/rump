//! A prompt that runs one command at a time against a session and prints
//! its result: [`core::repl`](crate::core::repl) with the session as what
//! runs each command. The prompt names the session's space.

use std::io::{self, BufRead, Write};

use crate::core::commands::Command;
use crate::core::repl;

use super::session::Session;

/// Runs commands in `session`'s space until end of input. A failed command
/// prints its error and the prompt continues. The space's engine outlives
/// the session, and so does what was inserted.
pub fn run(
    session: &Session,
    input: impl BufRead,
    output: impl Write,
) -> io::Result<()> {
    repl::run(
        input,
        output,
        || prompt(session),
        |command, output| execute(session, command, output),
    )
}

/// Like [`run`], on the terminal through a line editor, against the
/// caller's `session`. Ctrl-C, or Ctrl-D on an empty line, exits.
pub fn run_interactive(session: &Session) -> io::Result<()> {
    repl::run_interactive(
        || prompt(session),
        |command, output| execute(session, command, output),
    )
}

/// Runs `command`, printing the response or the error.
fn execute(
    session: &Session,
    command: Command<'_>,
    output: &mut impl Write,
) -> io::Result<()> {
    // The response borrows the engine, so it is printed inside the lock.
    session.execute(command, |result| match result {
        Ok(response) => writeln!(output, "{response}"),
        Err(error) => writeln!(output, "error: {error}"),
    })
}

/// `<space>> `, so the user can see which space their commands run in.
fn prompt(session: &Session) -> String {
    format!("{}> ", session.space().name)
}
