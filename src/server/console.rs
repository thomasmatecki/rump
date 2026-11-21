//! A prompt that runs one command at a time against a session and prints
//! its result: [`core::repl`](crate::core::repl) with the session as its
//! [`Shell`]. The prompt names the session's space.

use std::io::{self, BufRead, Write};

use crate::core::commands::Command;
use crate::core::repl::{self, Shell};

use super::session::Session;

/// Runs commands in `session`'s space until end of input. A failed command
/// prints its error and the prompt continues. The space's engine outlives
/// the session, and so does what was inserted.
pub fn run(
    session: &Session,
    input: impl BufRead,
    output: impl Write,
) -> io::Result<()> {
    repl::run(&mut { session }, input, output)
}

/// Like [`run`], on the terminal through a line editor, against the
/// caller's `session`. Ctrl-C, or Ctrl-D on an empty line, exits. Lines
/// are kept in `~/.rump_history` only with `history`.
pub fn run_interactive(session: &Session, history: bool) -> io::Result<()> {
    repl::run_interactive(&mut { session }, history)
}

impl Shell for &Session<'_> {
    /// `<space>> `, so the user can see which space their commands run in.
    fn prompt(&self) -> String {
        format!("{}> ", self.space().name)
    }

    /// Runs `command`, printing the response or the error.
    fn execute<W: Write>(
        &mut self,
        command: Command<'_>,
        output: &mut W,
    ) -> io::Result<()> {
        // The response borrows the engine, so it is printed inside the lock.
        Session::execute(self, command, |result| match result {
            Ok(response) => writeln!(output, "{response}"),
            Err(error) => writeln!(output, "error: {error}"),
        })
    }
}
