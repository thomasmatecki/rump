//! A prompt that reads one command at a time and prints its result.
//!
//! On a terminal, [`run_interactive`] gives line editing, history (saved to
//! `~/.rump_history`), hints from history, keyword completion on Tab, and
//! continuation lines while a `{` or `(` is open. Piped input goes through
//! [`run`], one command per line.

use std::borrow::Cow;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

use rustyline::completion::{Completer, Pair};
use rustyline::error::ReadlineError;
use rustyline::highlight::{CmdKind, Highlighter, MatchingBracketHighlighter};
use rustyline::hint::HistoryHinter;
use rustyline::validate::{ValidationContext, ValidationResult, Validator};
use rustyline::{Config, Context, Editor, Helper, Hinter};

use crate::core::commands::grammar::CommandParser;

use super::session::Session;

const HISTORY_FILE: &str = ".rump_history";

/// Offered on Tab, matched case-insensitively against the word before the
/// cursor.
const KEYWORDS: [&str; 7] =
    ["INSERT", "MATCHING", "MATCH", "AND", "OR", "NOT", "IN"];

/// Runs commands in `session`'s space until end of input. A failed command
/// prints its error and the prompt continues. The space's engine outlives
/// the session, and so does what was inserted. The prompt names the space.
pub fn run(
    session: &Session,
    input: impl BufRead,
    mut output: impl Write,
) -> io::Result<()> {
    let mut lines = input.lines();
    let parser = CommandParser::new();
    loop {
        write!(output, "{}", prompt(session))?;
        output.flush()?;
        let Some(line) = lines.next().transpose()? else {
            writeln!(output)?;
            return Ok(());
        };
        execute(session, &parser, &line, &mut output)?;
    }
}

/// Like [`run`], on the terminal through a line editor, against the
/// caller's `session`. Ctrl-C, or Ctrl-D on an empty line, exits.
pub fn run_interactive(session: &Session) -> io::Result<()> {
    let config = Config::builder()
        .auto_add_history(true)
        .history_ignore_space(true)
        .history_ignore_dups(true)
        .map_err(io::Error::other)?
        .build();

    let mut editor: Editor<ConsoleHelper, _> =
        Editor::with_config(config).map_err(io::Error::other)?;
    editor.set_helper(Some(ConsoleHelper::default()));

    let history = history_path();
    if let Some(path) = &history {
        // Missing on first run.
        let _ = editor.load_history(path);
    }

    let mut output = io::stdout().lock();
    let parser = CommandParser::new();
    loop {
        match editor.readline(&prompt(session)) {
            Ok(line) => execute(session, &parser, &line, &mut output)?,
            Err(ReadlineError::Interrupted | ReadlineError::Eof) => break,
            Err(e) => return Err(io::Error::other(e)),
        }
    }

    if let Some(path) = &history
        && let Err(e) = editor.save_history(path)
    {
        eprintln!("could not save history to {}: {e}", path.display());
    }
    Ok(())
}

/// Parses `line` and runs it, printing the response or the error. Blank
/// lines and `#` comments are skipped.
fn execute(
    session: &Session,
    parser: &CommandParser,
    line: &str,
    output: &mut impl Write,
) -> io::Result<()> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return Ok(());
    }
    let command = match parser.parse_str(line) {
        Ok(command) => command,
        Err(error) => {
            return writeln!(output, "error: invalid command: {error}");
        }
    };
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

fn history_path() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(HISTORY_FILE))
}

#[derive(Default, Helper, Hinter)]
struct ConsoleHelper {
    #[rustyline(Hinter)]
    hinter: HistoryHinter,
    brackets: MatchingBracketHighlighter,
}

impl Completer for ConsoleHelper {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Pair>)> {
        let start = line[..pos]
            .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .map_or(0, |i| i + 1);
        let word = &line[start..pos];
        if word.is_empty() {
            return Ok((pos, Vec::new()));
        }
        let candidates = KEYWORDS
            .iter()
            .filter(|k| {
                k.len() >= word.len()
                    && k[..word.len()].eq_ignore_ascii_case(word)
            })
            .map(|k| Pair {
                display: k.to_string(),
                replacement: format!("{k} "),
            })
            .collect();
        Ok((start, candidates))
    }
}

impl Highlighter for ConsoleHelper {
    fn highlight<'l>(&self, line: &'l str, pos: usize) -> Cow<'l, str> {
        self.brackets.highlight(line, pos)
    }

    fn highlight_char(&self, line: &str, pos: usize, kind: CmdKind) -> bool {
        self.brackets.highlight_char(line, pos, kind)
    }

    /// Dimmed, so a hint does not read as typed input.
    fn highlight_hint<'h>(&self, hint: &'h str) -> Cow<'h, str> {
        Cow::Owned(format!("\x1b[2m{hint}\x1b[0m"))
    }
}

impl Validator for ConsoleHelper {
    fn validate(
        &self,
        ctx: &mut ValidationContext<'_>,
    ) -> rustyline::Result<ValidationResult> {
        Ok(if is_open(ctx.input()) {
            ValidationResult::Incomplete
        } else {
            ValidationResult::Valid(None)
        })
    }
}

/// Whether `input` has an unclosed `{`, `(` or `'`, so Enter should start a
/// continuation line. Brackets inside strings don't count. A stray closing
/// bracket is left for the parser to report.
fn is_open(input: &str) -> bool {
    let mut depth = 0usize;
    let mut quoted = false;
    for c in input.chars() {
        match c {
            '\'' => quoted = !quoted,
            _ if quoted => {}
            '{' | '(' => depth += 1,
            '}' | ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    quoted || depth > 0
}

#[cfg(test)]
mod tests {
    use test_case::test_case;

    use super::*;

    #[test_case("MATCH {a=1}", false ; "closed")]
    #[test_case("MATCH {a=1", true ; "open brace")]
    #[test_case("INSERT (a=1 OR b=2", true ; "open paren")]
    #[test_case("MATCH {a='x", true ; "open string")]
    #[test_case("MATCH {a='{('}", false ; "brackets in string")]
    #[test_case("MATCH {a=1}}", false ; "stray close")]
    fn open_input(input: &str, expected: bool) {
        assert_eq!(is_open(input), expected);
    }

    #[test_case("MAT", &["MATCHING", "MATCH"] ; "prefix")]
    #[test_case("INSERT a=1 a", &["AND"] ; "lowercase")]
    #[test_case("MATCH {city", &[] ; "field name")]
    #[test_case("MATCH ", &[] ; "empty word")]
    fn completes_keywords(line: &str, expected: &[&str]) {
        let history = rustyline::history::DefaultHistory::new();
        let ctx = Context::new(&history);
        let (_, candidates) = ConsoleHelper::default()
            .complete(line, line.len(), &ctx)
            .unwrap();
        let names: Vec<_> =
            candidates.iter().map(|c| c.display.as_str()).collect();
        assert_eq!(names, expected);
    }
}
