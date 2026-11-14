//! A [`Space`] is a named, separate index, like a postgres schema or a redis
//! database: what is inserted in one space doesn't match in another.

use std::sync::RwLock;

use crate::core::commands::ast::Command;

use super::engine::{Engine, InvalidExpression, Response};

/// A named space on the server's one engine. Every space shares that
/// engine, behind a read-write lock: `MATCH`es run together, and an
/// `INSERT` runs alone.
pub struct Space<'e> {
    pub name: String,
    pub engine: &'e RwLock<dyn Engine + 'e>,
}

impl<'e> Space<'e> {
    pub fn new(
        name: impl Into<String>,
        engine: &'e RwLock<dyn Engine + 'e>,
    ) -> Self {
        Space {
            name: name.into(),
            engine,
        }
    }

    /// Runs `command` under the lock it needs, a read lock for a `MATCH` and a
    /// write lock for an `INSERT`, and passes the result to `f`. The response
    /// borrows the engine, so `f` runs before the lock is released.  A panic
    /// while another session held the lock doesn't poison it for the rest.
    pub fn execute<R>(
        &self,
        command: Command,
        f: impl FnOnce(Result<Response<'_>, InvalidExpression>) -> R,
    ) -> R {
        match command {
            Command::Insert { expr, document } => {
                let mut engine =
                    self.engine.write().unwrap_or_else(|e| e.into_inner());
                f(engine.execute_insert(expr, document))
            }
            Command::Match { assignment } => {
                let engine =
                    self.engine.read().unwrap_or_else(|e| e.into_inner());
                f(Ok(engine.execute_match(&assignment)))
            }
        }
    }
}
