//! Executes parsed commands against an in-memory index. [`Engine`] is what
//! an index implementation provides.
//!
//! - [`DnfEngine`]: normalizes each expression to DNF and indexes its
//!   conjunctions.

mod dnf;

use std::fmt;

use crate::core::assignment::KeyValue;
use crate::core::document::{Document, write_documents};
use crate::core::expr::ast::BooleanExpr;
use crate::core::schema::{FieldId, Schema};

pub use dnf::DnfEngine;

/// Stores documents under boolean expressions and finds the ones an
/// assignment satisfies. A space turns each `INSERT` and `MATCH` into a call
/// to the method of the same name, so command handling doesn't depend on
/// the engine.
///
/// An engine is shared by every session using its space, so it takes
/// `&self` and does its own locking. How is up to it: [`DnfEngine`]
/// normalizes an inserted expression before taking any lock, and holds a
/// write lock only to append it, so the costly step doesn't block matches.
///
/// An engine sees fields by their [`FieldId`]s, never their names: the
/// space maps names to ids with its schema first.
pub trait Engine: Send + Sync {
    /// What the engine is called in logs, e.g. `dnf`.
    const NAME: &'static str;

    /// `INSERT`: stores `document` under `expr`. Fails, storing nothing, if
    /// the engine can't index `expr`.
    fn insert(
        &self,
        expr: BooleanExpr<FieldId>,
        document: Document,
    ) -> Result<(), InvalidExpression>;

    /// `MATCH`: hands `f` every stored document whose expression
    /// `assignment` satisfies, in insertion order, each at most once, and
    /// returns what `f` does. The documents are borrowed from the engine, so
    /// a match copies none of them; `f` runs while the engine holds them
    /// still, so it mustn't insert. An attribute may repeat in
    /// `assignment`, giving it several values.
    fn match_<R>(
        &self,
        assignment: &FieldAssignment<'_>,
        f: impl FnOnce(Vec<&Document>) -> R,
    ) -> R;
}

/// A `MATCH`'s attributes, by field id, values borrowed from the command.
/// A space leaves out the attributes its schema doesn't have: no stored
/// expression tests them.
pub type FieldAssignment<'a> = [KeyValue<'a, FieldId>];

/// Why the engine can't index an `INSERT`'s expression: for [`DnfEngine`],
/// it expands to too many conjunctions. Parse errors come from the command
/// parser instead.
#[derive(Debug, Clone, thiserror::Error)]
#[error("invalid expression: {0}")]
pub struct InvalidExpression(pub String);

/// What a command returns. Borrows from the engine or the space, so it's
/// only seen inside the callback [`Space::execute`](super::space::Space::execute)
/// passes it to.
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
            Response::Inserted => f.write_str("<<inserted"),
            Response::Documents(docs) => write_documents(f, docs),
            Response::Schema(schema) => write!(f, "<<{schema}"),
        }
    }
}
