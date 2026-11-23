//! The query language's statements. The expression inside an `INSERT` is
//! parsed with the [`expr`](crate::core::expr) grammar.

pub mod error;

use lalrpop_util::{ParseError, lalrpop_mod};

use crate::core::assignment::KeyValue;
use crate::core::commands::error::CommandError;
use crate::core::document::Document;
use crate::core::expr::ast::BooleanExpr;
use crate::core::lexer::{COMMAND_KEYWORDS, Lexer, Tok};
use crate::core::value::ValueRef;

lalrpop_mod!(
    // See `expr::grammar`: redirects the reference doc's `.md` link.
    #[doc = "[boolean_expr]: crate::core::expr::grammar"]
    #[doc = include_str!("../../../docs/commands.md")]
    #[doc = include_str!("../../../docs/mermaid.html")]
    pub grammar,
    "/core/commands/grammar.rs"
);

/// A command, as the grammar parses it from text or
/// [`wire::decode`](crate::core::wire::decode) reads it from a message. A
/// `MATCH` borrows the text; an `INSERT` owns its expression and document,
/// which the server stores.
#[derive(Debug, PartialEq, Eq)]
pub enum Command<'a> {
    /// `INSERT <expr> MATCHING <document>`: store `document` under `expr`.
    Insert {
        expr: BooleanExpr,
        document: Document,
    },
    /// `MATCH <assignment>`: every document whose expression `assignment`
    /// satisfies. An attribute may repeat, giving it several values.
    Match {
        assignment: Vec<KeyValue<'a, &'a str>>,
    },
    /// `DESCRIBE [<space>]`: the schema of `space`, or of the session's
    /// space when it's `None`.
    Describe { space: Option<&'a str> },
}

/// A command parse error, quoting the offending token from the input.
pub type Error<'i> = ParseError<usize, Tok<'i>, CommandError>;

impl Command<'_> {
    /// The command's keyword, e.g. for logs: `INSERT`, `MATCH` or
    /// `DESCRIBE`, spelled as the lexer's [`COMMAND_KEYWORDS`] spells it.
    pub fn keyword(&self) -> &'static str {
        let tok = match self {
            Command::Insert { .. } => Tok::Insert,
            Command::Match { .. } => Tok::Match,
            Command::Describe { .. } => Tok::Describe,
        };
        COMMAND_KEYWORDS
            .iter()
            .find_map(|&(word, t)| (t == tok).then_some(word))
            .expect("every command starts with a keyword")
    }

    /// Whether the command holds a boolean value anywhere: in its
    /// expression, its document or its assignment. Only a connection at
    /// [`BOOLEAN_VERSION`](crate::core::wire::handshake::BOOLEAN_VERSION) or
    /// above can carry one.
    pub fn has_booleans(&self) -> bool {
        let boolean = |v: ValueRef<'_>| matches!(v, ValueRef::Boolean(_));
        match self {
            Command::Insert { expr, document } => {
                expr.terms()
                    .flat_map(|t| &t.values)
                    .any(|v| boolean(v.as_ref()))
                    || document.fields().any(|(_, v)| boolean(v.as_ref()))
            }
            Command::Match { assignment } => {
                assignment.iter().any(|kv| boolean(kv.value))
            }
            Command::Describe { .. } => false,
        }
    }
}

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
