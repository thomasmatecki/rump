//! A [`Space`] is a named, separate index, like a postgres schema or a redis
//! database: what is inserted in one space doesn't match in another.

use std::sync::RwLock;

use crate::core::commands::ast::Command;
use crate::core::schema::{Schema, TypeError};

use super::engine::{Engine, InvalidExpression, Response};

/// A named space on the server's one engine. Every space shares that
/// engine, behind a read-write lock: `MATCH`es run together, and an
/// `INSERT` runs alone.
///
/// The space's schema gives each attribute one type. It starts empty and
/// grows with each `INSERT`, whose expression may not compare an attribute
/// with values of two types, or of a type other than the schema's.
pub struct Space<'e> {
    pub name: String,
    // TODO(#31): every space shares this engine but has its own schema, so
    // spaces aren't separate yet. Each should own its engine.
    pub engine: &'e RwLock<dyn Engine + 'e>,
    schema: RwLock<Schema>,
}

/// Why a command didn't run.
#[derive(Debug, thiserror::Error)]
pub enum ExecuteError {
    /// An `INSERT` named an attribute with a type other than the space's.
    #[error(transparent)]
    Schema(#[from] TypeError),
    /// The engine can't index the expression.
    #[error(transparent)]
    Engine(#[from] InvalidExpression),
}

impl<'e> Space<'e> {
    pub fn new(
        name: impl Into<String>,
        engine: &'e RwLock<dyn Engine + 'e>,
    ) -> Self {
        Space {
            name: name.into(),
            engine,
            schema: RwLock::default(),
        }
    }

    /// Runs `command` under the lock it needs, a read lock for a `MATCH` and a
    /// write lock for an `INSERT`, and passes the result to `f`. The response
    /// borrows the engine, so `f` runs before the lock is released.  A panic
    /// while another session held the lock doesn't poison it for the rest.
    ///
    /// An `INSERT` fails if its expression conflicts with the schema, and
    /// adds its new attributes to the schema only once the engine has
    /// stored it. It locks the schema before the engine.
    pub fn execute<R>(
        &self,
        command: Command,
        f: impl FnOnce(Result<Response<'_>, ExecuteError>) -> R,
    ) -> R {
        match command {
            Command::Insert { expr, document } => {
                let mut schema =
                    self.schema.write().unwrap_or_else(|e| e.into_inner());
                let new = match schema.additions(expr.terms()) {
                    Ok(new) => new,
                    Err(e) => return f(Err(e.into())),
                };
                let mut engine =
                    self.engine.write().unwrap_or_else(|e| e.into_inner());
                let response = engine.execute_insert(expr, document);
                if response.is_ok() {
                    schema.add(new);
                }
                f(response.map_err(Into::into))
            }
            Command::Match { assignment } => {
                let engine =
                    self.engine.read().unwrap_or_else(|e| e.into_inner());
                f(Ok(engine.execute_match(&assignment)))
            }
        }
    }
}
