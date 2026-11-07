//! Statements of the query language, as parsed. They borrow the command
//! text, except for the document an `INSERT` stores.

use crate::core::assignment::KeyValueRef;
use crate::core::document::Document;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command<'a> {
    /// `INSERT <expr> MATCHING <document>`: store `document` under `expr`.
    /// `expr` is unparsed source text; the server parses it.
    Insert { expr: &'a str, document: Document },
    /// `MATCH <assignment>`: every document whose expression `assignment`
    /// satisfies. A key may repeat: that is a multi-valued attribute. Read
    /// it as an [`Assignment`](crate::core::assignment::Assignment).
    Match { assignment: Vec<KeyValueRef<'a>> },
}
