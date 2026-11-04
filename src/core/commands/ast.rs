//! Statements of the query language, as parsed.

use crate::core::assignment::Assignment;
use crate::core::document::Document;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// `INSERT <expr> MATCHING <document>`: store `document` under `expr`.
    /// `expr` is unparsed source text; the server parses it.
    Insert { expr: String, document: Document },
    /// `MATCH <assignment> [| <projection>]`: every document whose
    /// expression `assignment` satisfies. Without a projection the whole
    /// document is returned.
    Match {
        assignment: Assignment,
        projection: Option<Vec<Projection>>,
    },
}

/// One output field of a `MATCH`, in the order written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Projection {
    /// `&field`: taken from the matched document.
    Document(String),
    /// `$field`: echoed from the `MATCH` assignment.
    Assignment(String),
}
