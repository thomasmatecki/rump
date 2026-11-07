//! Statements of the query language, as parsed. They borrow the command
//! text, except for the document an `INSERT` stores.

use crate::core::assignment::KeyValueRef;
use crate::core::document::Document;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command<'a> {
    /// `INSERT <expr> MATCHING <document>`: store `document` under `expr`.
    /// `expr` is unparsed source text; the server parses it.
    Insert { expr: &'a str, document: Document },
    /// `MATCH <assignment> [| <projection>]`: every document whose
    /// expression `assignment` satisfies. Without a projection the whole
    /// document is returned. A key may repeat: that is a multi-valued
    /// attribute.
    Match {
        assignment: Vec<KeyValueRef<'a>>,
        projection: Option<Vec<Projection<'a>>>,
    },
}

/// One output field of a `MATCH`, in the order written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Projection<'a> {
    /// `&field`: taken from the matched document.
    Document(&'a str),
    /// `$field`: echoed from the `MATCH` assignment.
    Assignment(&'a str),
}
