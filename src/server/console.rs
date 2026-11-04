//! A prompt that reads one command per line and prints its result.

use std::io::{self, BufRead, Write};

use super::engine::Engine;

const PROMPT: &str = "default> ";

/// Runs until end of input. A failed command prints its error and the
/// prompt continues.
pub fn run(input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    let mut engine = Engine::new();
    let mut lines = input.lines();
    loop {
        write!(output, "{PROMPT}")?;
        output.flush()?;
        let Some(line) = lines.next().transpose()? else {
            writeln!(output)?;
            return Ok(());
        };
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match engine.execute(line) {
            Ok(response) => writeln!(output, "{response}")?,
            Err(error) => writeln!(output, "error: {error}")?,
        }
    }
}
