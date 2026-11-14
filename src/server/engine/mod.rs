//! Executes parsed commands against an in-memory index. [`Engine`] is what
//! an index implementation provides; [`Engine::execute_insert`] and
//! [`Engine::execute_match`] run commands the same way for all of them.
//!
//! - [`DnfEngine`]: normalizes each expression to DNF and indexes its
//!   conjunctions.

mod dnf;

use std::fmt;

use crate::core::assignment::Assignment;
use crate::core::document::{Document, write_documents, write_inserted};
use crate::core::expr::ast::BooleanExpr;
use crate::core::expr::grammar::ExprParser;

pub use dnf::DnfEngine;

/// Stores documents under boolean expressions and finds the ones an
/// assignment satisfies. Implement [`insert`](Self::insert) and
/// [`match_`](Self::match_); [`execute_insert`](Self::execute_insert) and
/// [`execute_match`](Self::execute_match) turn a parsed command into calls
/// to them, so command handling doesn't depend on the engine.
pub trait Engine {
    /// Stores `document` under `expr`. Returns how many entries the
    /// expression added to the index, which is engine-defined: for
    /// [`DnfEngine`], its conjunctions. Fails if the engine can't index
    /// `expr`.
    fn insert(
        &mut self,
        expr: BooleanExpr,
        document: Document,
    ) -> Result<usize, InvalidExpression>;

    /// Every stored document whose expression `assignment` satisfies, in
    /// insertion order, each at most once. An attribute may repeat in
    /// `assignment`, giving it several values.
    fn match_(&self, assignment: &Assignment<'_>) -> Vec<&Document>;

    /// An `INSERT`. Its expression is parsed here, so every engine gets the
    /// same [`BooleanExpr`]. Fails if it doesn't parse, or the engine
    /// rejects it.
    fn execute_insert(
        &mut self,
        expr: &str,
        document: Document,
    ) -> Result<Response<'_>, InvalidExpression> {
        let expr = ExprParser::new()
            .parse_str(expr)
            .map_err(|e| InvalidExpression(e.to_string()))?;
        Ok(Response::Inserted(self.insert(expr, document)?))
    }

    /// A `MATCH`. Takes `&self`, so matches can share the engine.
    fn execute_match(&self, assignment: &Assignment<'_>) -> Response<'_> {
        Response::Documents(self.match_(assignment))
    }
}

/// Why an `INSERT`'s expression was rejected: it didn't parse, or the engine
/// can't index it (for [`DnfEngine`], it expands to too many conjunctions).
/// Rendered to text, because parse errors carry tokens that borrow the
/// command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidExpression(pub String);

/// Borrows the engine, so drop it before the next
/// [`execute_insert`](Engine::execute_insert).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Response<'e> {
    /// How many entries the expression added to the index; see
    /// [`Engine::insert`].
    Inserted(usize),
    /// In insertion order, each document at most once. Borrowed from the
    /// engine, so a `MATCH` copies no documents.
    Documents(Vec<&'e Document>),
}

/// The README's output format.
impl fmt::Display for Response<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Response::Inserted(n) => write_inserted(f, n),
            Response::Documents(docs) => write_documents(f, docs),
        }
    }
}

impl fmt::Display for InvalidExpression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid expression: {}", self.0)
    }
}

impl std::error::Error for InvalidExpression {}
