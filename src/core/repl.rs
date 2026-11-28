//! A prompt that reads one command at a time, parses it, and hands it to
//! a [`Shell`] to run and print: the server's `--console` runs it against a
//! session, the client sends it to a server.
//!
//! On a terminal, [`run_interactive`] gives line editing, history (kept
//! in `~/.rump_history` if asked), hints from history, keyword completion
//! on Tab, and
//! continuation lines while a `{`, `(` or `'` is open. Piped input goes
//! through [`run`], one command per line. Either way, blank lines and `#`
//! comments are skipped, and a line that doesn't parse prints its error
//! and isn't run.

use std::borrow::Cow;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

use rustyline::completion::{Completer, Pair};
use rustyline::error::ReadlineError;
use rustyline::highlight::{CmdKind, Highlighter, MatchingBracketHighlighter};
use rustyline::hint::HistoryHinter;
use rustyline::validate::{ValidationContext, ValidationResult, Validator};
use rustyline::{Config, Context, Editor, Helper, Hinter};

use crate::core::commands::Command;
use crate::core::commands::grammar::CommandParser;
use crate::core::lexer::COMMAND_KEYWORDS;

const HISTORY_FILE: &str = ".rump_history";

/// What a REPL runs commands against.
pub trait Shell {
    /// Written before each line, so it can change between commands.
    fn prompt(&self) -> String;

    /// Runs `command` and prints its result to `output`.
    fn execute<W: Write>(
        &mut self,
        command: Command<'_>,
        output: &mut W,
    ) -> io::Result<()>;
}

/// Reads commands from `input` until it ends, writing `shell`'s prompt
/// before each, and has `shell` run each one and print its result to
/// `output`.
pub fn run<W: Write>(
    shell: &mut impl Shell,
    input: impl BufRead,
    mut output: W,
) -> io::Result<()> {
    let mut lines = input.lines();
    let parser = CommandParser::new();
    loop {
        write!(output, "{}", shell.prompt())?;
        output.flush()?;
        let Some(line) = lines.next().transpose()? else {
            writeln!(output)?;
            return Ok(());
        };
        parse_and(&parser, &line, &mut output, shell)?;
    }
}

/// Like [`run`], on the terminal through a line editor, printing to
/// stdout. Ctrl-C, or Ctrl-D on an empty line, exits. Up-arrow recalls
/// earlier lines; with `history`, also those of earlier runs, loaded from
/// `~/.rump_history` and saved back on exit.
pub fn run_interactive(
    shell: &mut impl Shell,
    history: bool,
) -> io::Result<()> {
    let config = Config::builder()
        .auto_add_history(true)
        .history_ignore_space(true)
        .history_ignore_dups(true)
        .map_err(io::Error::other)?
        .build();

    let mut editor: Editor<CommandHelper, _> =
        Editor::with_config(config).map_err(io::Error::other)?;
    editor.set_helper(Some(CommandHelper::default()));

    let history = history.then(history_path).flatten();
    if let Some(path) = &history {
        // Missing on first run.
        let _ = editor.load_history(path);
    }

    let mut output = io::stdout().lock();
    let parser = CommandParser::new();
    loop {
        match editor.readline(&shell.prompt()) {
            Ok(line) => parse_and(&parser, &line, &mut output, shell)?,
            Err(ReadlineError::Interrupted | ReadlineError::Eof) => break,
            Err(e) => return Err(io::Error::other(e)),
        }
    }

    if let Some(path) = &history
        && let Err(e) = editor.save_history(path)
    {
        tracing::warn!(path = %path.display(), error = %e, "history save failed");
    }
    Ok(())
}

/// Parses `line` and has `shell` run it, or prints why it doesn't parse.
/// Blank lines and `#` comments are skipped.
fn parse_and(
    parser: &CommandParser,
    line: &str,
    output: &mut impl Write,
    shell: &mut impl Shell,
) -> io::Result<()> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return Ok(());
    }
    match parser.parse_str(line) {
        Ok(command) => shell.execute(command, output),
        // TODO(#62): `syntax error[code]:` with a caret under the spot.
        Err(error) => writeln!(output, "error: invalid command: {error}"),
    }
}

fn history_path() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(HISTORY_FILE))
}

#[derive(Default, Helper, Hinter)]
struct CommandHelper {
    #[rustyline(Hinter)]
    hinter: HistoryHinter,
    brackets: MatchingBracketHighlighter,
}

impl Completer for CommandHelper {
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
        // The parser's keywords, matched case-insensitively against the word
        // before the cursor.
        let candidates = COMMAND_KEYWORDS
            .iter()
            .map(|(k, _)| k)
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

impl Highlighter for CommandHelper {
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

impl Validator for CommandHelper {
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
    #[test_case("des", &["DESCRIBE"] ; "describe")]
    #[test_case("INSERT age BET", &["BETWEEN"] ; "between")]
    fn completes_keywords(line: &str, expected: &[&str]) {
        let history = rustyline::history::DefaultHistory::new();
        let ctx = Context::new(&history);
        let (_, candidates) = CommandHelper::default()
            .complete(line, line.len(), &ctx)
            .unwrap();
        let names: Vec<_> =
            candidates.iter().map(|c| c.display.as_str()).collect();
        assert_eq!(names, expected);
    }

    /// Records the commands it's given.
    #[derive(Default)]
    struct Recorder {
        seen: Vec<String>,
    }

    impl Shell for Recorder {
        fn prompt(&self) -> String {
            "> ".into()
        }

        fn execute<W: Write>(
            &mut self,
            command: Command<'_>,
            output: &mut W,
        ) -> io::Result<()> {
            self.seen.push(format!("{command:?}"));
            writeln!(output, "ran")
        }
    }

    /// Blank lines and comments are skipped, a line that doesn't parse
    /// prints its error, and the rest reach the shell parsed, each after a
    /// prompt.
    #[test]
    fn runs_each_parsed_line() {
        let input = "MATCH {a=1}\n\n# note\nMATCH {\nDESCRIBE\n";
        let mut output = Vec::new();
        let mut recorder = Recorder::default();
        run(&mut recorder, input.as_bytes(), &mut output).unwrap();
        assert_eq!(recorder.seen.len(), 2);
        let output = String::from_utf8(output).unwrap();
        assert!(output.starts_with("> ran\n> > > error: invalid command"));
        assert!(output.ends_with("> ran\n> \n"));
    }
}
