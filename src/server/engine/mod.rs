//! Executes parsed commands against an in-memory index. [`Engine`] is what
//! an index implementation provides; [`Engine::execute_insert`] and
//! [`Engine::execute_match`] run commands the same way for all of them.
//!
//! - [`DnfEngine`]: normalizes each expression to DNF and indexes its
//!   conjunctions.

mod dnf;

use std::fmt;

use crate::core::document::{Document, write_documents, write_inserted};
use crate::core::expr::ast::BooleanExpr;
use crate::core::schema::{FieldId, Schema};
use crate::core::value::ValueRef;

pub use dnf::DnfEngine;

/// Stores documents under boolean expressions and finds the ones an
/// assignment satisfies. Implement [`prepare`](Self::prepare),
/// [`insert`](Self::insert) and [`match_`](Self::match_);
/// [`execute_insert`](Self::execute_insert) and
/// [`execute_match`](Self::execute_match) turn a parsed command into calls
/// to them, so command handling doesn't depend on the engine.
///
/// An insert has two steps, so the costly one doesn't block matches: a
/// space runs [`prepare`](Self::prepare) under a read lock, alongside
/// `MATCH`es, and only [`insert`](Self::insert) under the write lock.
///
/// An engine sees fields by their [`FieldId`]s, never their names: the
/// space maps names to ids with its schema first.
pub trait Engine {
    /// An expression in the form this engine indexes: for [`DnfEngine`],
    /// its DNF.
    type Prepared;

    /// Turns `expr` into the form [`insert`](Self::insert) takes. Fails if
    /// the engine can't index it. Other inserts may run between this and
    /// `insert`, so the result mustn't depend on what they change.
    fn prepare(
        &self,
        expr: BooleanExpr<FieldId>,
    ) -> Result<Self::Prepared, InvalidExpression>;

    /// Stores `document` under `prepared`.
    fn insert(&mut self, prepared: Self::Prepared, document: Document);

    /// Every stored document whose expression `assignment` satisfies, in
    /// insertion order, each at most once. An attribute may repeat in
    /// `assignment`, giving it several values.
    fn match_(&self, assignment: &FieldAssignment<'_>) -> Vec<&Document>;

    /// An `INSERT`, once its expression is [`prepare`](Self::prepare)d.
    fn execute_insert(
        &mut self,
        prepared: Self::Prepared,
        document: Document,
    ) -> Response<'_> {
        self.insert(prepared, document);
        Response::Inserted
    }

    /// A `MATCH`. Takes `&self`, so matches can share the engine.
    fn execute_match(&self, assignment: &FieldAssignment<'_>) -> Response<'_> {
        Response::Documents(self.match_(assignment))
    }
}

/// A `MATCH`'s attributes, by field id, values borrowed from the command.
/// A space leaves out the attributes its schema doesn't have: no stored
/// expression tests them.
pub type FieldAssignment<'a> = [(FieldId, ValueRef<'a>)];

/// Why the engine can't index an `INSERT`'s expression: for [`DnfEngine`],
/// it expands to too many conjunctions. Parse errors come from the command
/// parser instead.
#[derive(Debug, Clone, thiserror::Error)]
#[error("invalid expression: {0}")]
pub struct InvalidExpression(pub String);

/// Borrows the engine, so drop it before the next
/// [`execute_insert`](Engine::execute_insert).
#[derive(Debug)]
pub enum Response<'e> {
    /// The document is stored.
    Inserted,
    /// In insertion order, each document at most once. Borrowed from the
    /// engine, so a `MATCH` copies no documents.
    Documents(Vec<&'e Document>),
    /// A space's schema, for `DESCRIBE`. Borrowed from the space.
    Schema(&'e Schema),
}

/// The README's output format.
impl fmt::Display for Response<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Response::Inserted => write_inserted(f),
            Response::Documents(docs) => write_documents(f, docs),
            Response::Schema(schema) => write!(f, "<<{schema}"),
        }
    }
}
