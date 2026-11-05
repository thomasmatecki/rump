//! Executes parsed commands against one in-memory index.

use std::borrow::Cow;
use std::fmt;

use crate::core::assignment::{KeyValueRef, Value};
use crate::core::commands::{self, ast::Command, ast::Projection};
use crate::core::document::Document;
use crate::core::expr::{self, normalize::DisjunctiveNormalForm};
use crate::core::index::ConjunctionIndex;

/// One `INSERT` stores one document but may add several conjunctions, all
/// pointing back at it.
pub struct Engine {
    index: ConjunctionIndex,
    documents: Vec<Document>,
    /// Addressed by conjunction id; the document each conjunction maps to.
    owners: Vec<usize>,
    /// Built once rather than per command (#21).
    commands: commands::grammar::CommandParser,
    exprs: expr::grammar::ExprParser,
}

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

/// Parse errors carry the parser's tokens, which borrow the input, so they
/// are rendered to text here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Command(String),
    Expr(String),
}

impl Engine {
    pub fn new() -> Self {
        Self {
            index: ConjunctionIndex::new(),
            documents: Vec::new(),
            owners: Vec::new(),
            commands: commands::grammar::CommandParser::new(),
            exprs: expr::grammar::ExprParser::new(),
        }
    }

    pub fn execute(&mut self, text: &str) -> Result<Response<'_>, Error> {
        let command = self
            .commands
            .parse_str(text)
            .map_err(|e| Error::Command(e.to_string()))?;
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
    ) -> Result<Response<'static>, Error> {
        let parsed = self
            .exprs
            .parse_str(expr)
            .map_err(|e| Error::Expr(e.to_string()))?;
        let dnf = DisjunctiveNormalForm::try_from(parsed)
            .map_err(|e| Error::Expr(e.to_string()))?;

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
            Response::Inserted(n) => write!(f, "<<inserted {n} conjunction(s)"),
            Response::Documents(docs) => {
                writeln!(f, "<<[")?;
                for doc in docs {
                    writeln!(f, "    {doc}")?;
                }
                write!(f, "]")
            }
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Command(e) => write!(f, "invalid command: {e}"),
            Error::Expr(e) => write!(f, "invalid expression: {e}"),
        }
    }
}

impl std::error::Error for Error {}
