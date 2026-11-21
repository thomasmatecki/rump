//! The REPL's [`Shell`] for a server.

use std::io::{self, Write};

use tokio::runtime::Runtime;

use super::{Connection, Printed, prompt};
use crate::core::commands::Command;
use crate::core::repl::Shell;

/// The REPL's side of a connection: sends each command and prints the
/// reply.
pub(super) struct Client {
    /// One thread: the prompt waits on the user, then on one reply at a
    /// time.
    runtime: Runtime,
    connection: Connection,
    addr: String,
}

impl Client {
    /// Connects to `addr`.
    pub(super) fn connect(addr: &str) -> io::Result<Self> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let connection = runtime.block_on(Connection::connect(addr))?;
        Ok(Client {
            runtime,
            connection,
            addr: addr.to_owned(),
        })
    }
}

impl Shell for Client {
    /// Reads the connection's space each time, so it follows the session.
    fn prompt(&self) -> String {
        prompt(self.connection.space.as_deref(), &self.addr)
    }

    /// Sends `command` and prints the reply.
    fn execute<W: Write>(
        &mut self,
        command: Command<'_>,
        output: &mut W,
    ) -> io::Result<()> {
        let response =
            self.runtime.block_on(self.connection.request(&command))?;
        writeln!(output, "{}", Printed(response))
    }
}
