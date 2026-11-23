//! A [`Space`] is a named, separate index, like a postgres schema or a redis
//! database: what is inserted in one space doesn't match in another.

use std::sync::RwLock;
#[cfg(test)]
use std::sync::RwLockWriteGuard;

use tracing::debug;

use crate::core::assignment::KeyValue;
use crate::core::commands::Command;
use crate::core::expr::ast::BooleanExpr;
use crate::core::schema::{FieldId, Schema, TypeMismatch};

use super::engine::{DnfEngine, Engine, InvalidExpression, Response};
use super::{read, write};

/// A named space: its schema, and the engine `E` indexing its expressions.
///
/// The schema has a read-write lock; the engine does its own locking (see
/// [`Engine`]). A command never holds the schema's lock while it calls the
/// engine. An `INSERT` checks its expression against the schema and maps
/// its names to ids, then hands it to the engine's
/// [`insert`](Engine::insert); a `MATCH` maps its names, then calls
/// [`match_`](Engine::match_).
///
/// The schema gives each attribute one type. It starts empty and grows with
/// each `INSERT` whose expression names new attributes, which it may not
/// compare with values of two types, or of a type other than the schema's.
/// An attribute stays in the schema even if the engine then rejects the
/// expression that added it.
pub struct Space<E: Engine = DnfEngine> {
    pub name: String,
    schema: RwLock<Schema>,
    engine: E,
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
            engine,
        }
    }

    /// Runs `command` and passes the result to `f`. The response borrows the
    /// engine or the schema, so `f` runs while they're still locked. A panic
    /// while another session held a lock doesn't poison it for the rest.
    #[tracing::instrument(
        name = "space",
        level = "debug",
        skip_all,
        fields(space = %self.name)
    )]
    pub fn execute<R>(
        &self,
        command: Command,
        f: impl FnOnce(Result<Response<'_>, ExecuteError>) -> R,
    ) -> R {
        match command {
            Command::Insert { expr, document } => {
                let expr = match self.to_ids(expr) {
                    Ok(expr) => expr,
                    Err(e) => return f(Err(e)),
                };
                match self.engine.insert(expr, document) {
                    Ok(()) => f(Ok(Response::Inserted)),
                    Err(e) => f(Err(e.into())),
                }
            }
            Command::Match { assignment } => {
                let assignment = match self.resolve(&assignment) {
                    Ok(assignment) => assignment,
                    Err(e) => return f(Err(e)),
                };
                f(Ok(Response::Documents(self.engine.match_(&assignment))))
            }
            // A session sends `DESCRIBE <name>` to the space it names.
            Command::Describe { .. } => {
                let schema = read(&self.schema);
                f(Ok(Response::Schema(&schema)))
            }
        }
    }

    /// Holds the schema's write lock, so commands on the space wait for the
    /// guard to drop. For tests of what waiting does to other spaces.
    #[cfg(test)]
    pub(crate) fn lock_schema(&self) -> RwLockWriteGuard<'_, Schema> {
        write(&self.schema)
    }

    /// `expr` with each attribute name replaced by its id, after checking
    /// it against the schema and adding the attributes the schema doesn't
    /// have yet. Takes the schema's write lock only if there are new
    /// attributes. The `INSERT` counterpart of [`resolve`](Self::resolve).
    #[tracing::instrument(level = "debug", skip_all)]
    fn to_ids(
        &self,
        expr: BooleanExpr,
    ) -> Result<BooleanExpr<FieldId>, ExecuteError> {
        let attributes = expr.attributes()?;
        let read_schema = read(&self.schema);
        let new = read_schema.additions(&attributes)?;
        if new.is_empty() {
            return Ok(expr.to_ids(&read_schema));
        }
        debug!(attributes = ?new, "adding new attributes");
        drop(read_schema);
        let mut write_schema = write(&self.schema);
        write_schema.add(&new)?;
        Ok(expr.to_ids(&write_schema))
    }

    /// `assignment` with each field name replaced by its id, leaving out
    /// the names the schema doesn't have: no stored expression tests them.
    /// Fails on the first value of a type other than its field's.
    #[tracing::instrument(level = "debug", skip_all)]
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
                    debug!(
                        attribute = %kv.key,
                        expected = ?expected,
                        actual = ?actual,
                        "type mismatch"
                    );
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

    /// The index keys `TRUE` as `1`. That's safe only because a field has
    /// one type, so a boolean never meets an integer: matching a boolean
    /// field with `1`, or an integer field with `TRUE`, is a type error,
    /// not a match.
    #[test]
    fn booleans_never_meet_integers() {
        let space = Space::new("s", DnfEngine::new());
        run(&space, "INSERT done MATCHING {id=1}");
        run(&space, "INSERT n = 1 MATCHING {id=2}");
        assert_eq!(run(&space, "MATCH {done=TRUE}"), "<<[\n    {id=1}\n]");
        assert_eq!(run(&space, "MATCH {n=1}"), "<<[\n    {id=2}\n]");
        assert_eq!(
            run(&space, "MATCH {done=1}"),
            "error: attribute done is boolean, not integer",
        );
        assert_eq!(
            run(&space, "MATCH {n=TRUE}"),
            "error: attribute n is integer, not boolean",
        );
        assert_eq!(
            run(&space, "INSERT done = 1 MATCHING {id=3}"),
            "error: attribute done is boolean, not integer",
        );
    }
}
