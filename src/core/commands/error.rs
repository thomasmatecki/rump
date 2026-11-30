//! User-facing errors from parsing a command.

use crate::core::decimal::DecimalError;
use crate::core::document::DuplicateAttribute;
use crate::core::expr::error::ExprError;
use crate::core::lexer::LexError;

/// Raised from grammar actions as `ParseError::User`, so it carries no
/// location of its own.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CommandError {
    /// Kept as written, since it can't be represented as an `i64`.
    #[error("integer literal {0} does not fit in an i64")]
    IntegerOverflow(String),
    /// A document literal such as `{id=3, id=4}` repeats a key.
    #[error(transparent)]
    DuplicateAttribute(#[from] DuplicateAttribute),
    /// From the lexer: input no token starts with.
    #[error(transparent)]
    Lex(#[from] LexError),
    /// A decimal value with more than 6 places, which nothing can equal,
    /// or out of range.
    #[error(transparent)]
    Decimal(#[from] DecimalError),
    /// From the expression grammar, parsing an `INSERT`'s expression.
    #[error(transparent)]
    Expr(#[from] ExprError),
}
