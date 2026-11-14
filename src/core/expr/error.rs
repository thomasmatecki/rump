//! User-facing errors from parsing and normalizing expressions.

use std::fmt;

use crate::core::lexer::LexError;

/// Parse-time variants are raised from grammar actions as
/// `ParseError::User`, so they carry no location of their own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprError {
    /// Kept as written, since it can't be represented as an `i64`.
    IntegerOverflow(String),
    /// e.g. `3 = 4`: there is no field to index on. Holds the clause as
    /// written.
    NoField(String),
    /// e.g. `age = state`: the index only compares a field to values. Holds
    /// the clause as written.
    TwoFields(String),
    /// e.g. `a IN {}`: the attribute is compared with no values anywhere in
    /// the expression, so it has no type.
    NoValues(String),
    /// e.g. `a = 1 OR a = 'x'`: the attribute is compared with integers and
    /// strings.
    MixedTypes(String),
    /// Expanding to DNF would exceed `limit` conjunctions.
    TooManyConjunctions { limit: usize },
    /// From the lexer: input no token starts with.
    Lex(LexError),
}

impl fmt::Display for ExprError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExprError::Lex(e) => write!(f, "{e}"),
            ExprError::IntegerOverflow(literal) => {
                write!(f, "integer literal {literal} does not fit in an i64")
            }
            ExprError::NoField(c) => {
                write!(f, "clause {c} does not reference a field")
            }
            ExprError::TwoFields(c) => {
                write!(f, "clause {c} compares two fields")
            }
            ExprError::NoValues(a) => {
                write!(f, "attribute {a} is compared with no values")
            }
            ExprError::MixedTypes(a) => {
                write!(f, "attribute {a} is compared with integers and strings")
            }
            ExprError::TooManyConjunctions { limit } => {
                write!(
                    f,
                    "expression expands to more than {limit} conjunctions"
                )
            }
        }
    }
}

impl std::error::Error for ExprError {}

impl From<LexError> for ExprError {
    fn from(e: LexError) -> Self {
        ExprError::Lex(e)
    }
}
