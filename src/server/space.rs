//! A [`Space`] is a named, separate index, like a postgres schema or a redis
//! database: what is inserted in one space doesn't match in another.

use std::sync::RwLock;

use crate::core::commands::ast::Command;
use crate::core::schema::{Schema, TypeError};

use super::engine::{Engine, InvalidExpression, Response};

/// A named space: its schema and the engine indexing its expressions,
/// behind one read-write lock, so `MATCH`es run together and an `INSERT`
/// runs alone.
///
/// The schema gives each attribute one type. It starts empty and grows with
/// each `INSERT`, whose expression may not compare an attribute with values
/// of two types, or of a type other than the schema's.
pub struct Space {
    pub name: String,
    store: RwLock<Store>,
}

/// What a space holds in memory. One lock covers both, so the schema always
/// describes what the engine has stored.
struct Store {
    schema: Schema,
    engine: Box<dyn Engine + Send + Sync>,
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

impl Space {
    /// An empty space, indexed by `engine`.
    pub fn new(
        name: impl Into<String>,
        engine: impl Engine + Send + Sync + 'static,
    ) -> Self {
        Space {
            name: name.into(),
            store: RwLock::new(Store {
                schema: Schema::default(),
                engine: Box::new(engine),
            }),
        }
    }

    /// Runs `command` under the lock it needs, a read lock for a `MATCH` and a
    /// write lock for an `INSERT`, and passes the result to `f`. The response
    /// borrows the engine, so `f` runs before the lock is released.  A panic
    /// while another session held the lock doesn't poison it for the rest.
    ///
    /// An `INSERT` fails if its expression conflicts with the schema, and
    /// adds its new attributes to the schema only once the engine has
    /// stored it.
    pub fn execute<R>(
        &self,
        command: Command,
        f: impl FnOnce(Result<Response<'_>, ExecuteError>) -> R,
    ) -> R {
        match command {
            Command::Insert { expr, document } => {
                let mut store =
                    self.store.write().unwrap_or_else(|e| e.into_inner());
                let Store { schema, engine } = &mut *store;
                let new = match schema.additions(expr.terms()) {
                    Ok(new) => new,
                    Err(e) => return f(Err(e.into())),
                };
                let response = engine.execute_insert(expr, document);
                if response.is_ok() {
                    schema.add(new);
                }
                f(response.map_err(Into::into))
            }
            Command::Match { assignment } => {
                let store =
                    self.store.read().unwrap_or_else(|e| e.into_inner());
                f(Ok(store.engine.execute_match(&assignment)))
            }
        }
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
        assert_eq!(
            run(&b, "INSERT age='x' MATCHING {id=2}"),
            "<<inserted 1 conjunction(s)"
        );
    }
}
