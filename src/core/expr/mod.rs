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

use crate::core::decimal::{Decimal, DecimalError};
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

/// A value as the grammar reads it, before it knows what the value is for:
/// a set's member or a comparison's bound. A decimal is kept as written
/// either way; binding to a field decides whether its places fit.
#[derive(Debug, Clone, PartialEq)]
pub enum Literal<'i> {
    Value(Value),
    /// `[0-9]+\.[0-9]+` as written, its sign apart.
    Decimal {
        negative: bool,
        digits: &'i str,
    },
}

impl Literal<'_> {
    /// As a member of a set. Fails on a decimal of more than 18 digits.
    fn into_value<'i>(self) -> Result<Value, Error<'i>> {
        match self {
            Literal::Value(v) => Ok(v),
            Literal::Decimal { negative, digits } => {
                Decimal::parse_signed(negative, digits)
                    .map(Value::Decimal)
                    .map_err(decimal_error)
            }
        }
    }

    /// As an ordering comparison's bound: an integer or a decimal. Fails
    /// quoting `clause` on a string or a boolean.
    fn into_bound<'i>(self, clause: &str) -> Result<Bound, Error<'i>> {
        match self {
            Literal::Value(Value::Integer(i)) => Ok(Bound::Integer(i)),
            Literal::Decimal { negative, digits } => {
                Decimal::parse_signed(negative, digits)
                    .map(Bound::Decimal)
                    .map_err(decimal_error)
            }
            Literal::Value(Value::Decimal(d)) => Ok(Bound::Decimal(d)),
            Literal::Value(Value::String(_)) => Err(ParseError::User {
                error: ExprError::CannotOrderString(clause.to_string()),
            }),
            Literal::Value(Value::Boolean(_)) => Err(ParseError::User {
                error: ExprError::CannotOrderBoolean(clause.to_string()),
            }),
        }
    }
}

/// An ordering comparison's bound.
enum Bound {
    Integer(i64),
    Decimal(Decimal),
}

impl Bound {
    /// As a decimal, for a `BETWEEN` with a decimal at its other end.
    fn decimal(self) -> Decimal {
        match self {
            Bound::Decimal(d) => d,
            Bound::Integer(i) => Decimal::from_integer(i),
        }
    }
}

fn decimal_error<'i>(error: DecimalError) -> Error<'i> {
    ParseError::User {
        error: ExprError::Decimal(error),
    }
}

/// `literal` as a set's member, for the grammar.
fn member<'i>(literal: Literal<'_>) -> Result<Value, Error<'i>> {
    literal.into_value()
}

/// A set's members, for the grammar. With a decimal among them, the
/// integers are decimals too, `{12.5, 10}` is `{12.5, 10.0}`, so a term
/// holds one kind of value, as the wire format expects. In place: a set
/// with no decimal is returned as it is.
fn members<'i>(mut values: Vec<Value>) -> Result<Vec<Value>, Error<'i>> {
    if values.iter().any(|v| matches!(v, Value::Decimal(_))) {
        for v in &mut values {
            if let Value::Integer(i) = *v {
                *v = Value::Decimal(Decimal::from_integer(i));
            }
        }
    }
    Ok(values)
}

/// `field op value` as a term, for the grammar, or an error if `value` is a
/// string or a boolean: only numbers are ordered. `clause` is the
/// comparison as written.
fn comparison_term<'i>(
    field: String,
    op: Comparison,
    value: Literal<'_>,
    clause: &str,
) -> Result<Term, Error<'i>> {
    Ok(match value.into_bound(clause)? {
        Bound::Integer(i) => Term::compare(field, op, i),
        Bound::Decimal(r) => Term::compare_decimal(field, op, r),
    })
}

/// `field BETWEEN lo AND hi` (`NOT BETWEEN` when `negated`) as a term, for
/// the grammar, or an error if a bound isn't a number. With a decimal at
/// either end, both are decimals, at the larger of their places:
/// `BETWEEN 9 AND 9.75` is `BETWEEN 9.00 AND 9.75`. Fails if that leaves
/// an end with more than an `i64` of digits. `clause` is the clause as
/// written.
fn between_term<'i>(
    field: String,
    negated: bool,
    lo: Literal<'_>,
    hi: Literal<'_>,
    clause: &str,
) -> Result<Term, Error<'i>> {
    Ok(match (lo.into_bound(clause)?, hi.into_bound(clause)?) {
        (Bound::Integer(lo), Bound::Integer(hi)) => {
            Term::between(field, negated, lo, hi)
        }
        (lo, hi) => {
            let (lo, hi) = (lo.decimal(), hi.decimal());
            let places = lo.places().max(hi.places());
            let at_places = |d: Decimal| {
                d.with_places(places).ok_or_else(|| {
                    decimal_error(DecimalError::OutOfRange(d.to_string()))
                })
            };
            Term::between_decimal(
                field,
                negated,
                at_places(lo)?,
                at_places(hi)?,
            )
        }
    })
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
