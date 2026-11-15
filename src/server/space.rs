//! A [`Space`] is a named, separate index, like a postgres schema or a redis
//! database: what is inserted in one space doesn't match in another.

use std::sync::RwLock;

use crate::core::commands::ast::Command;
use crate::core::expr::ast::BooleanExpr;
use crate::core::schema::{Schema, TypeError};

use super::engine::{DnfEngine, Engine, InvalidExpression, Response};

/// A named space: its schema, and the engine `E` indexing its expressions.
///
/// Each has its own read-write lock, and a command never holds two at once.
/// `MATCH`es share the engine's read lock. An `INSERT` checks its
/// expression against the schema, has the engine
/// [`prepare`](Engine::prepare) it under the read lock, alongside
/// `MATCH`es, and takes the write lock only to [`insert`](Engine::insert)
/// it.
///
/// The schema gives each attribute one type. It starts empty and grows with
/// each `INSERT` whose expression names new attributes, which it may not
/// compare with values of two types, or of a type other than the schema's.
/// An attribute stays in the schema even if the engine then rejects the
/// expression that added it.
pub struct Space<E: Engine = DnfEngine> {
    pub name: String,
    schema: RwLock<Schema>,
    engine: RwLock<E>,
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
    /// A `DESCRIBE` named a space that isn't open.
    #[error("no space named {0}")]
    NoSuchSpace(String),
}

impl<E: Engine> Space<E> {
    /// An empty space, indexed by `engine`.
    pub fn new(name: impl Into<String>, engine: E) -> Self {
        Space {
            name: name.into(),
            schema: RwLock::default(),
            engine: RwLock::new(engine),
        }
    }

    /// Runs `command` and passes the result to `f`. The response borrows the
    /// engine, so `f` runs while the engine is still locked. A panic while
    /// another session held a lock doesn't poison it for the rest.
    pub fn execute<R>(
        &self,
        command: Command,
        f: impl FnOnce(Result<Response<'_>, ExecuteError>) -> R,
    ) -> R {
        match command {
            Command::Insert { expr, document } => {
                let prepared = match self.prepare(expr) {
                    Ok(prepared) => prepared,
                    Err(e) => return f(Err(e)),
                };
                let mut engine =
                    self.engine.write().unwrap_or_else(|e| e.into_inner());
                f(Ok(engine.execute_insert(prepared, document)))
            }
            Command::Match { assignment } => {
                let engine =
                    self.engine.read().unwrap_or_else(|e| e.into_inner());
                f(Ok(engine.execute_match(&assignment)))
            }
            // A session sends `DESCRIBE <name>` to the space it names.
            Command::Describe { .. } => {
                let schema =
                    self.schema.read().unwrap_or_else(|e| e.into_inner());
                f(Ok(Response::Schema(&schema)))
            }
        }
    }

    /// Checks `expr` against the schema, adding the attributes it names
    /// that the schema doesn't have yet, then has the engine prepare it.
    /// Takes the schema's write lock only if there are new attributes, and
    /// only the engine's read lock.
    fn prepare(&self, expr: BooleanExpr) -> Result<E::Prepared, ExecuteError> {
        let attributes = expr.attributes()?;
        let schema = self.schema.read().unwrap_or_else(|e| e.into_inner());
        let new = schema.additions(&attributes)?;
        drop(schema);
        if !new.is_empty() {
            let mut schema =
                self.schema.write().unwrap_or_else(|e| e.into_inner());
            schema.add(&new)?;
        }
        let engine = self.engine.read().unwrap_or_else(|e| e.into_inner());
        Ok(engine.prepare(expr)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::commands::grammar::CommandParser;
    use crate::server::engine::DnfEngine;

    /// Runs `text` in `space` and prints the result, as the console would.
    fn run(space: &Space, text: &str) -> String {
        let command = CommandParser::new().parse_str(text).unwrap();
        space.execute(command, |result| match result {
            Ok(response) => response.to_string(),
            Err(error) => format!("error: {error}"),
        })
    }

    /// Each space has its own index and schema: an `INSERT` in one neither
    /// matches in the other nor types its attributes there.
    #[test]
    fn spaces_are_separate() {
        let a = Space::new("a", DnfEngine::new());
        let b = Space::new("b", DnfEngine::new());
        run(&a, "INSERT age=1 MATCHING {id=1}");
        assert_eq!(run(&b, "MATCH {age=1}"), "<<[\n]");
        assert_eq!(run(&b, "INSERT age='x' MATCHING {id=2}"), "<<inserted");
    }
}
