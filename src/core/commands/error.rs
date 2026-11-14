//! User-facing errors from parsing a command.

use std::fmt;

use crate::core::expr::error::ExprError;
use crate::core::lexer::LexError;

/// Raised from grammar actions as `ParseError::User`, so it carries no
/// location of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandError {
    /// Kept as written, since it can't be represented as an `i64`.
    IntegerOverflow(String),
    /// A document literal such as `{id=3, id=4}` repeats a key.
    DuplicateField(String),
    /// From the lexer: input no token starts with.
    Lex(LexError),
    /// From the expression grammar, parsing an `INSERT`'s expression.
    Expr(ExprError),
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommandError::Lex(e) => write!(f, "{e}"),
            CommandError::Expr(e) => write!(f, "{e}"),
            CommandError::IntegerOverflow(literal) => {
                write!(f, "integer literal {literal} does not fit in an i64")
            }
            CommandError::DuplicateField(key) => {
                write!(f, "document repeats field {key}")
            }
        }
    }
}

impl std::error::Error for CommandError {}

impl From<LexError> for CommandError {
    fn from(e: LexError) -> Self {
        CommandError::Lex(e)
    }
}
