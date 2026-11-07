//! Executes parsed commands against an in-memory index. [`Engine`] is what
//! an index implementation provides; [`Engine::execute`] runs commands the
//! same way for all of them.
//!
//! - [`DnfEngine`]: normalizes each expression to DNF and indexes its
//!   conjunctions.

mod dnf;

use std::fmt;

use crate::core::assignment::Assignment;
use crate::core::commands::ast::Command;
use crate::core::document::{Document, write_documents, write_inserted};
use crate::core::expr::ast::BooleanExpr;
use crate::core::expr::grammar::ExprParser;
use crate::core::wire;

pub use dnf::DnfEngine;

/// Stores documents under boolean expressions and finds the ones an
/// assignment satisfies. Implement [`insert`](Self::insert) and
/// [`match_`](Self::match_); [`execute`](Self::execute) turns a parsed
/// command into calls to them, so command handling doesn't depend on the
/// engine.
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
    /// insertion order, each at most once. A key may repeat in
    /// `assignment`: that is a multi-valued attribute.
    fn match_(&self, assignment: &Assignment<'_>) -> Vec<&Document>;

    /// Runs a command the caller has parsed. An `INSERT`'s expression is
    /// parsed here, so every engine gets the same [`BooleanExpr`]. Fails
    /// only on an `INSERT` whose expression doesn't parse, or that the
    /// engine rejects.
    fn execute(
        &mut self,
        command: Command,
    ) -> Result<Response<'_>, InvalidExpression> {
        match command {
            Command::Insert { expr, document } => {
                let expr = ExprParser::new()
                    .parse_str(expr)
                    .map_err(|e| InvalidExpression(e.to_string()))?;
                Ok(Response::Inserted(self.insert(expr, document)?))
            }
            Command::Match { assignment } => {
                Ok(Response::Documents(self.match_(&assignment)))
            }
        }
    }
}

/// Why an `INSERT`'s expression was rejected: it didn't parse, or the engine
/// can't index it (for [`DnfEngine`], it expands to too many conjunctions).
/// Rendered to text, because parse errors carry tokens that borrow the
/// command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidExpression(pub String);

/// Borrows the engine, so drop it before the next
/// [`execute`](Engine::execute).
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

/// What the server sends back for a result; see [`wire`].
impl From<&Response<'_>> for wire::Response {
    fn from(response: &Response<'_>) -> Self {
        match response {
            Response::Inserted(n) => wire::Response::Inserted(*n as u64),
            Response::Documents(docs) => wire::Response::Documents(
                docs.iter().map(|doc| (&**doc).into()).collect(),
            ),
        }
    }
}

impl From<&InvalidExpression> for wire::Response {
    fn from(error: &InvalidExpression) -> Self {
        wire::Response::Error(error.to_string())
    }
}

impl fmt::Display for InvalidExpression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid expression: {}", self.0)
    }
}

impl std::error::Error for InvalidExpression {}

#[cfg(test)]
mod tests {
    use rkyv::rancor;

    use super::*;
    use crate::core::commands::grammar::CommandParser;

    /// A reply sent over the network prints exactly as the console prints
    /// the same result.
    #[test]
    fn wire_response_prints_like_the_console() {
        let parser = CommandParser::new();
        let mut engine = DnfEngine::new();
        let mut run = |text: &str| {
            let command = parser.parse_str(text).expect("parses");
            let (printed, sent): (String, wire::Response) =
                match engine.execute(command) {
                    Ok(response) => (response.to_string(), (&response).into()),
                    Err(e) => (format!("error: {e}"), (&e).into()),
                };
            let bytes = rkyv::to_bytes::<rancor::Error>(&sent).unwrap();
            let received =
                rkyv::access::<wire::ArchivedResponse, rancor::Error>(&bytes)
                    .unwrap();
            assert_eq!(received.to_string(), printed, "{text}");
        };
        run("INSERT city='NYC' AND age=25 MATCHING {id=3, name='a'}");
        run("INSERT city IN {'NYC', 'ATL'} MATCHING {id=8}");
        run("INSERT city= MATCHING {id=9}");
        run("MATCH {city='NYC' age=25}");
        run("MATCH {city='LA'}");
    }
}
