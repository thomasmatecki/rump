//! Executes parsed commands against one in-memory index.

use std::borrow::Cow;
use std::fmt;

use crate::core::assignment::{KeyValueRef, Value};
use crate::core::commands::ast::{Command, Projection};
use crate::core::document::{Document, write_documents, write_inserted};
use crate::core::expr::{self, normalize::DisjunctiveNormalForm};
use crate::core::index::ConjunctionIndex;
use crate::core::wire;

/// One `INSERT` stores one document but may add several conjunctions, all
/// pointing back at it.
pub struct Engine {
    index: ConjunctionIndex,
    documents: Vec<Document>,
    /// Addressed by conjunction id; the document each conjunction maps to.
    owners: Vec<usize>,
    /// Built once rather than per `INSERT` (#21).
    exprs: expr::grammar::ExprParser,
}

/// Why an `INSERT`'s expression was rejected: it didn't parse, or it
/// expands to too many conjunctions. Rendered to text, because parse errors
/// carry tokens that borrow the command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidExpression(pub String);

/// Borrows the engine, so drop it before the next
/// [`execute`](Engine::execute).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Response<'e> {
    /// How many conjunctions the expression expanded to.
    Inserted(usize),
    /// In insertion order, each document at most once. Borrowed from the
    /// engine unless a projection built it, so a `MATCH` copies no
    /// documents.
    Documents(Vec<Cow<'e, Document>>),
}

impl Engine {
    pub fn new() -> Self {
        Self {
            index: ConjunctionIndex::new(),
            documents: Vec::new(),
            owners: Vec::new(),
            exprs: expr::grammar::ExprParser::new(),
        }
    }

    /// Runs a command the caller has parsed. Fails only on an `INSERT`
    /// whose expression doesn't parse or normalize.
    pub fn execute(
        &mut self,
        command: Command,
    ) -> Result<Response<'_>, InvalidExpression> {
        match command {
            Command::Insert { expr, document } => self.insert(expr, document),
            Command::Match {
                assignment,
                projection,
            } => Ok(self.match_(&assignment, projection.as_deref())),
        }
    }

    fn insert(
        &mut self,
        expr: &str,
        document: Document,
    ) -> Result<Response<'static>, InvalidExpression> {
        let parsed = self
            .exprs
            .parse_str(expr)
            .map_err(|e| InvalidExpression(e.to_string()))?;
        let dnf = DisjunctiveNormalForm::try_from(parsed)
            .map_err(|e| InvalidExpression(e.to_string()))?;

        let doc_id = self.documents.len();
        self.documents.push(document);
        let count = dnf.len();
        for conjunction in dnf {
            let conj_id = self.index.insert(conjunction);
            debug_assert_eq!(conj_id, self.owners.len());
            self.owners.push(doc_id);
        }
        Ok(Response::Inserted(count))
    }

    fn match_(
        &self,
        assignment: &[KeyValueRef],
        projection: Option<&[Projection]>,
    ) -> Response<'_> {
        let mut doc_ids: Vec<_> = self
            .index
            .match_iter(assignment)
            .map(|conj_id| self.owners[conj_id])
            .collect();
        doc_ids.sort_unstable();
        doc_ids.dedup();

        let documents = doc_ids
            .into_iter()
            .map(|id| &self.documents[id])
            .map(|doc| match projection {
                None => Cow::Borrowed(doc),
                Some(fields) => Cow::Owned(project(doc, assignment, fields)),
            })
            .collect();
        Response::Documents(documents)
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

/// A field missing from its source is left out. `$field` takes the first
/// value when the assignment repeats the key. The grammar lets a projection
/// name a field twice; the first wins rather than failing a query that
/// already matched.
fn project(
    doc: &Document,
    assignment: &[KeyValueRef],
    projection: &[Projection],
) -> Document {
    let mut fields: Vec<(String, Value)> = Vec::new();
    for p in projection {
        let (key, value) = match *p {
            Projection::Document(key) => (key, doc.get(key).cloned()),
            Projection::Assignment(key) => (
                key,
                assignment
                    .iter()
                    .find(|kv| kv.key == key)
                    .map(|kv| kv.value.to_owned()),
            ),
        };
        if let Some(value) = value
            && !fields.iter().any(|(k, _)| k == key)
        {
            fields.push((key.to_string(), value));
        }
    }
    Document::new(fields).expect("keys are deduplicated above")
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
        let mut engine = Engine::new();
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
        run("MATCH {city='NYC' age=25} | {&name, $age}");
        run("MATCH {city='LA'}");
    }
}
