//! Boolean expressions, from text to the DNF the index stores:
//!
//! 1. The grammar parses text into an [`ast`] tree, building each clause
//!    directly as a [`Term`].
//! 2. [`normalize`] pushes `NOT` down to the terms (De Morgan), distributes
//!    `AND` over `OR` in the same pass, and simplifies each conjunction.

pub mod ast;
pub mod error;
pub mod normalize;

use std::cell::RefCell;

use lalrpop_util::{ParseError, lalrpop_mod};

use crate::core::expr::error::ExprError;
use crate::core::lexer::{EXPR_KEYWORDS, Lexer, Tok};
use crate::core::term::{Comparison, Term};
use crate::core::value::Value;

lalrpop_mod!(
    // The first definition of a link reference wins, so this sends the
    // reference doc's `[commands]` link to the module instead of the `.md`
    // file it names on GitHub.
    #[doc = "[commands]: crate::core::commands::grammar"]
    #[doc = include_str!("../../../docs/boolean_expr.md")]
    #[doc = include_str!("../../../docs/mermaid.html")]
    pub grammar,
    "/core/expr/grammar.rs"
);

/// An expression parse error, quoting the offending token from the input.
pub type Error<'i> = ParseError<usize, Tok<'i>, ExprError>;

/// `field op value` as a term, for the grammar, or an error if `value` is a
/// string or a boolean: only integers are ordered. `clause` is the comparison
/// as written.
fn comparison_term<'i>(
    field: String,
    op: Comparison,
    value: Value,
    clause: &str,
) -> Result<Term, Error<'i>> {
    Ok(Term::compare(field, op, ordered(value, clause)?))
}

/// `field BETWEEN lo AND hi` (`NOT BETWEEN` when `negated`) as a term, for
/// the grammar, or an error if a bound isn't an integer. `clause` is the
/// clause as written.
fn between_term<'i>(
    field: String,
    negated: bool,
    lo: Value,
    hi: Value,
    clause: &str,
) -> Result<Term, Error<'i>> {
    let (lo, hi) = (ordered(lo, clause)?, ordered(hi, clause)?);
    Ok(Term::between(field, negated, lo, hi))
}

/// `value` as an integer, or an error quoting `clause` if it's a string or
/// a boolean: only integers are ordered.
fn ordered<'i>(value: Value, clause: &str) -> Result<i64, Error<'i>> {
    match value {
        Value::Integer(i) => Ok(i),
        Value::String(_) => Err(ParseError::User {
            error: ExprError::CannotOrderString(clause.to_string()),
        }),
        Value::Boolean(_) => Err(ParseError::User {
            error: ExprError::CannotOrderBoolean(clause.to_string()),
        }),
    }
}

/// `parse_str` on each of the grammar's parsers: lexes `input` with the
/// expression keywords and parses it. `Clause` is `pub` for tests. Each parse gets an empty
/// [`BooleanExpr`](ast::BooleanExpr) to build, which allocates nothing
/// until a rule appends to it; only `Expr`'s rules do.
macro_rules! parse_str {
    ($($parser:ident -> $output:ty),* $(,)?) => {$(
        impl grammar::$parser {
            pub fn parse_str<'i>(&self, input: &'i str) -> Result<$output, Error<'i>> {
                let expr = RefCell::default();
                let tokens = Lexer::new(input, EXPR_KEYWORDS)
                    .map(|t| t.map_err(ExprError::from));
                self.parse(input, &expr, tokens)
            }
        }
    )*};
}

parse_str! {
    ExprParser -> ast::BooleanExpr<String>,
    ClauseParser -> crate::core::term::Term,
}

#[cfg(test)]
mod grammar_tests;
