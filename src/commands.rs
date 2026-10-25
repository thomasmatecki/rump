//! The query language's statements, as the client parses them. The
//! expression inside an `INSERT` is only lexed and passed on as text; see
//! [`expr`](crate::expr) for the server-side grammar.

pub mod ast;
pub mod error;

use lalrpop_util::lalrpop_mod;

lalrpop_mod!(
    // See `expr::grammar`: redirects the reference doc's `.md` link.
    #[doc = "[boolean_expr]: crate::expr::grammar"]
    #[doc = include_str!("../docs/commands.md")]
    #[doc = include_str!("../docs/mermaid.html")]
    pub grammar,
    "/commands/grammar.rs"
);

#[cfg(test)]
mod grammar_tests;
