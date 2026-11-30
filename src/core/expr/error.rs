//! User-facing errors from parsing and normalizing expressions.

use crate::core::decimal::DecimalError;
use crate::core::lexer::LexError;

/// Parse-time variants are raised from grammar actions as
/// `ParseError::User`, so they carry no location of their own.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ExprError {
    /// Kept as written, since it can't be represented as an `i64`.
    #[error("integer literal {0} does not fit in an i64")]
    IntegerOverflow(String),
    /// e.g. `3 = 4`: there is no field to index on. Holds the clause as
    /// written.
    #[error("clause {0} does not reference a field")]
    NoField(String),
    /// e.g. `age = state`: the index only compares a field with values.
    /// Holds the clause as written.
    #[error("clause {0} compares two fields")]
    TwoFields(String),
    /// e.g. `name > 'm'`: only numbers can be ordered. Holds the clause as
    /// written.
    #[error(
        "clause {0} orders a string; only numbers can be compared with <, <=, > or >="
    )]
    CannotOrderString(String),
    /// e.g. `done > FALSE`: only numbers can be ordered. Holds the clause
    /// as written.
    #[error(
        "clause {0} orders a boolean; only numbers can be compared with <, <=, > or >="
    )]
    CannotOrderBoolean(String),
    /// A decimal literal with too many places for a set, or out of range.
    #[error(transparent)]
    Decimal(#[from] DecimalError),
    /// Expanding to DNF would exceed `limit` conjunctions.
    #[error("expression expands to more than {limit} conjunctions")]
    TooManyConjunctions { limit: usize },
    /// A conjunction would have more than `limit` `∈` terms on one key,
    /// e.g. a very long `tag = 'a' AND tag = 'b' AND …`.
    #[error(
        "expression has more than {limit} terms on one field in a conjunction"
    )]
    TooManyTermsOnKey { limit: usize },
    /// An operator joins more subtrees than precede it. `at` is the
    /// operator's position among the expression's ops, from 0.
    #[error("operator {at} has fewer operands than it joins")]
    MissingOperands { at: usize },
    /// An `AND` or `OR` that joins nothing. `at` as above.
    #[error("operator {at} joins no operands")]
    NoOperands { at: usize },
    /// The ops leave `subtrees` expressions instead of one: 0 when there
    /// are no ops, 2 or more when operators are missing.
    #[error("ops make {subtrees} expressions, not one")]
    NotOneExpression { subtrees: usize },
    /// The expression nests deeper than `limit`.
    #[error("expression nests more than {limit} levels deep")]
    TooDeep { limit: usize },
    /// From the lexer: input no token starts with.
    #[error(transparent)]
    Lex(#[from] LexError),
}
