//! A [`Space`] is a named, separate index, like a postgres schema or a redis
//! database: what is inserted in one space doesn't match in another.

use std::sync::RwLock;

use crate::core::assignment::KeyValue;
use crate::core::commands::Command;
use crate::core::expr::ast::BooleanExpr;
use crate::core::schema::{FieldId, Schema, TypeMismatch};

use super::engine::{DnfEngine, Engine, InvalidExpression, Response};
use super::{read, write};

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
// TODO(#59): snapshot reads, so a `MATCH` never waits for an `INSERT`.
pub struct Space<E: Engine = DnfEngine> {
    pub name: String,
    schema: RwLock<Schema>,
    engine: RwLock<E>,
}

/// Why a command didn't run.
#[derive(Debug, thiserror::Error)]
pub enum ExecuteError {
    /// An `INSERT` or `MATCH` named an attribute with a type other than the space's.
    #[error(transparent)]
    Schema(#[from] TypeMismatch),
    /// A`MATCH` with a field that doesn't exist in the schema.
    #[error("no field named {0}")]
    NoSuchField(String),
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

                let mut engine = write(&self.engine);
                engine.insert(prepared, document);
                f(Ok(Response::Inserted))
            }
            Command::Match { assignment } => {
                let assignment = match self.resolve(&assignment) {
                    Ok(assignment) => assignment,
                    Err(e) => return f(Err(e)),
                };
                let engine = read(&self.engine);
                // TODO(#57): release the lock before `f` encodes the reply.
                let match_ = engine.match_(&assignment);
                let response = Response::Documents(match_);
                f(Ok(response))
            }
            // A session sends `DESCRIBE <name>` to the space it names.
            Command::Describe { .. } => {
                let schema = read(&self.schema);
                f(Ok(Response::Schema(&schema)))
            }
        }
    }

    /// Checks `expr` against the schema, adding the attributes it names that
    /// the schema doesn't have yet, replaces their names with ids, then has the
    /// engine prepare it. Takes the schema's write lock only if there are new
    /// attributes, and only the engine's read lock.
    fn prepare(&self, expr: BooleanExpr) -> Result<E::Prepared, ExecuteError> {
        let attributes = expr.attributes()?;
        let schema = read(&self.schema);
        let new = schema.additions(&attributes)?;
        let expr = if new.is_empty() {
            expr.to_ids(&schema)
        } else {
            drop(schema);
            let mut schema = write(&self.schema);
            schema.add(&new)?;
            expr.to_ids(&schema)
        };
        let engine = read(&self.engine);
        Ok(engine.prepare(expr)?)
    }

    /// `assignment` with each field name replaced by its id, leaving out
    /// the names the schema doesn't have: no stored expression tests them.
    /// Fails on the first value of a type other than its field's.
    fn resolve<'a>(
        &self,
        assignment: &[KeyValue<'a, &str>],
    ) -> Result<Vec<KeyValue<'a, FieldId>>, ExecuteError> {
        let schema = read(&self.schema);

        assignment
            .iter()
            .filter_map(|kv| {
                let field = schema.field(kv.key)?;
                // TODO(#54): strict mode: fail on a field the schema doesn't have rather than leave it out:
                //                .ok_or_else(|| {
                //                    ExecuteError::NoSuchField(kv.key.to_string())
                //                })?;

                let expected = *field.ty();
                let actual = kv.value.ty();
                if expected != actual {
                    return Some(Err(TypeMismatch {
                        attribute: kv.key.to_string(),
                        expected,
                        actual,
                    }
                    .into()));
                }

                Some(Ok(KeyValue {
                    key: field.id(),
                    value: kv.value,
                }))
            })
            .collect()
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

    /// The engine sees field ids: matches find documents by the ids of the
    /// fields named, whichever order the schema added them in.
    #[test]
    fn matches_by_field_id() {
        let space = Space::new("s", DnfEngine::new());
        run(&space, "INSERT b=2 MATCHING {id=1}");
        run(&space, "INSERT a=1 AND b=2 MATCHING {id=2}");
        assert_eq!(
            run(&space, "MATCH {a=1 b=2}"),
            "<<[\n    {id=1}\n    {id=2}\n]"
        );
        assert_eq!(run(&space, "MATCH {b=2}"), "<<[\n    {id=1}\n]");
        assert_eq!(
            run(&space, "MATCH {b=2 unknown=3}"),
            "<<[\n    {id=1}\n]",
            "a field the schema doesn't have is left out"
        );
        assert_eq!(
            run(&space, "MATCH {b='x'}"),
            "error: attribute b is integer, not string",
        );
    }

    /// A field compared only with `{}` gets no type, so no id, and its
    /// terms normalize away: `NOT tag IN {}` always holds.
    #[test]
    fn untyped_fields_insert_and_match() {
        let space = Space::new("s", DnfEngine::new());
        let inserted =
            run(&space, "INSERT a=1 AND NOT tag IN {} MATCHING {id=1}");
        assert_eq!(inserted, "<<inserted");
        assert_eq!(run(&space, "MATCH {a=1}"), "<<[\n    {id=1}\n]");
        assert_eq!(
            run(&space, "DESCRIBE"),
            "<<{\n    fields={\n        a=(integer)\n    }\n}"
        );
    }
}
