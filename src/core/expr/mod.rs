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

    // The generated `parse` takes the private `ast::ExprBuilder`, so it
    // can't be called from outside `expr`; `parse_str` is the entry point.
    #[allow(private_interfaces)]
    pub grammar,
    "/core/expr/grammar.rs"
);

/// An expression parse error, quoting the offending token from the input.
pub type Error<'i> = ParseError<usize, Tok<'i>, ExprError>;

impl grammar::ExprParser {
    /// Lexes `input` with the expression keywords, parses it into an
    /// `ExprBuilder`, and finishes it. Fails on a syntax error, or if an
    /// attribute is compared with no values, or with values of both types.
    pub fn parse_str<'i>(
        &self,
        input: &'i str,
    ) -> Result<ast::BooleanExpr, Error<'i>> {
        let builder = RefCell::default();

        self.parse(input, &builder, Lexer::new(input, EXPR_KEYWORDS))?;

        builder
            .into_inner()
            .finish()
            .map_err(|error| ParseError::User { error })
    }
}

/// `parse_str` on each of the grammar's other parsers: lexes `input` with
/// the expression keywords and parses it. Each parse gets an empty
/// `ExprBuilder`, which allocates nothing until a rule appends to it; only
/// `Expr`'s rules do.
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
    ClauseParser -> ast::Clause<'i>,
    FieldParser -> &'i str,
    ValueParser -> crate::core::value::Value,
    ValueSetParser -> Vec<crate::core::value::Value>,
    IntParser -> i64,
    StrParser -> String,
}

#[cfg(test)]
mod grammar_tests;
