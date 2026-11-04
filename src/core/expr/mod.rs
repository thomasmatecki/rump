//! Boolean expressions, from text to the DNF the index stores:
//!
//! 1. The grammar parses text into an [`ast`] tree, building each clause
//!    directly as a [`Term`](crate::core::term::Term).
//! 2. [`normalize`] pushes `NOT` down to the terms (De Morgan), distributes
//!    `AND` over `OR` in the same pass, and simplifies each conjunction.

pub mod ast;
pub mod error;
pub mod normalize;

use lalrpop_util::lalrpop_mod;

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

#[cfg(test)]
mod grammar_tests;
