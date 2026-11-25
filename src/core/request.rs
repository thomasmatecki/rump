//! A command as a client sends it and the server runs it: a parsed
//! [`Command`] plus what the wire adds, such as the field ids a client
//! has cached. [`wire::encode`](crate::core::wire::encode) writes one and
//! [`wire::decode`](crate::core::wire::decode) reads it back.

use crate::core::assignment::KeyValue;
use crate::core::commands::{self, Command};
use crate::core::document::Document;
use crate::core::expr::ast::BooleanExpr;
use crate::core::lexer::Tok;
use crate::core::schema::FieldId;

/// A field of a `MATCH`, by its name or, from a client that caches them,
/// by the id the space gave it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FieldRef<'a> {
    Name(&'a str),
    Id(FieldId),
}

/// A command, with the fields the text leaves out. A `MATCH` borrows its
/// names and values; an `INSERT` owns its expression and document, which
/// the server stores.
#[derive(Debug, PartialEq, Eq)]
pub enum Request<'a> {
    /// See [`Command::Insert`].
    Insert {
        expr: BooleanExpr<String>,
        document: Document,
    },
    /// See [`Command::Match`]. A field by id needs `epoch`, the epoch of
    /// the space its id is from.
    Match {
        assignment: Vec<KeyValue<'a, FieldRef<'a>>>,
        epoch: Option<u64>,
    },
    /// See [`Command::Describe`]: only the fields from `from` on. Text asks
    /// for all of them; a client that caches ids asks for the ones it's
    /// missing.
    Describe {
        space: Option<&'a str>,
        from: FieldId,
    },
}

impl Request<'_> {
    /// The command's keyword, as [`Command::keyword`] spells it.
    pub fn keyword(&self) -> &'static str {
        commands::keyword(match self {
            Request::Insert { .. } => Tok::Insert,
            Request::Match { .. } => Tok::Match,
            Request::Describe { .. } => Tok::Describe,
        })
    }
}

/// `command` as text sends it: every field by name, all of a schema.
impl<'a> From<Command<'a>> for Request<'a> {
    fn from(command: Command<'a>) -> Self {
        match command {
            Command::Insert { expr, document } => {
                Request::Insert { expr, document }
            }
            Command::Match { assignment } => Request::Match {
                assignment: assignment
                    .into_iter()
                    .map(|kv| KeyValue {
                        key: FieldRef::Name(kv.key),
                        value: kv.value,
                    })
                    .collect(),
                epoch: None,
            },
            Command::Describe { space } => Request::Describe {
                space,
                from: FieldId::FIRST,
            },
        }
    }
}
