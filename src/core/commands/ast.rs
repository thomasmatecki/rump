//! Statements of the query language, as parsed. A `MATCH` borrows the
//! command text; an `INSERT` owns its expression and document, which the
//! server stores.

use crate::core::assignment::KeyValue;
use crate::core::document::Document;
use crate::core::expr::ast::BooleanExpr;

#[derive(Debug, PartialEq, Eq)]
pub enum Command<'a> {
    /// `INSERT <expr> MATCHING <document>`: store `document` under `expr`.
    Insert {
        expr: BooleanExpr,
        document: Document,
    },
    /// `MATCH <assignment>`: every document whose expression `assignment`
    /// satisfies. An attribute may repeat, giving it several values.
    Match {
        assignment: Vec<KeyValue<'a, &'a str>>,
    },
    /// `DESCRIBE [<space>]`: the schema of `space`, or of the session's
    /// space when it's `None`.
    Describe { space: Option<&'a str> },
}
