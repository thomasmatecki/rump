//! The query language's statements. The expression inside an `INSERT` is
//! parsed with the [`expr`](crate::core::expr) grammar.

pub mod ast;
pub mod error;

use lalrpop_util::{ParseError, lalrpop_mod};

use crate::core::commands::ast::Command;
use crate::core::commands::error::CommandError;
use crate::core::lexer::{COMMAND_KEYWORDS, Lexer, Tok};

lalrpop_mod!(
    // See `expr::grammar`: redirects the reference doc's `.md` link.
    #[doc = "[boolean_expr]: crate::core::expr::grammar"]
    #[doc = include_str!("../../../docs/commands.md")]
    #[doc = include_str!("../../../docs/mermaid.html")]
    pub grammar,
    "/core/commands/grammar.rs"
);

/// A command parse error, quoting the offending token from the input.
pub type Error<'i> = ParseError<usize, Tok<'i>, CommandError>;

impl grammar::CommandParser {
    /// Lexes `input` with the command keywords and parses it.
    pub fn parse_str<'i>(
        &self,
        input: &'i str,
    ) -> Result<Command<'i>, Error<'i>> {
        let tokens = Lexer::new(input, COMMAND_KEYWORDS)
            .map(|t| t.map_err(CommandError::from));
        self.parse(input, tokens)
    }
}

#[cfg(test)]
mod grammar_tests;
