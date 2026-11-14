//! Boolean expressions, from text to the DNF the index stores:
//!
//! 1. The grammar parses text into an [`ast`] tree, building each clause
//!    directly as a [`Term`](crate::core::term::Term).
//! 2. [`normalize`] pushes `NOT` down to the terms (De Morgan), distributes
//!    `AND` over `OR` in the same pass, and simplifies each conjunction.

pub mod ast;
pub mod error;
pub mod normalize;

use std::cell::RefCell;

use lalrpop_util::{ParseError, lalrpop_mod};

use crate::core::expr::error::ExprError;
use crate::core::lexer::{EXPR_KEYWORDS, Lexer, Tok};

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

/// `parse_str` on each of the grammar's parsers: lexes `input` with the
/// expression keywords and parses it. Each parse gets an empty
/// [`BooleanExpr`](ast::BooleanExpr) to build, which allocates nothing
/// until a rule appends to it; only `Expr`'s rules do.
macro_rules! parse_str {
    ($($parser:ident -> $output:ty),* $(,)?) => {$(
        impl grammar::$parser {
            pub fn parse_str<'i>(&self, input: &'i str) -> Result<$output, Error<'i>> {
                let expr = RefCell::default();
                self.parse(input, &expr, Lexer::new(input, EXPR_KEYWORDS))
            }
        }
    )*};
}

parse_str! {
    ExprParser -> ast::BooleanExpr,
    ClauseParser -> crate::core::term::Term,
    FieldParser -> String,
    ValueParser -> crate::core::assignment::Value,
    ValueSetParser -> Vec<crate::core::assignment::Value>,
    IntParser -> i64,
    StrParser -> String,
}

#[cfg(test)]
mod grammar_tests;
