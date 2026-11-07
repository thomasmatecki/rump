//! What the client and the server send each other (#18, #19): commands and
//! responses, serialized with rkyv.
//!
//! These are owned types, separate from the parser's [`ast::Command`], so the
//! wire format changes only when [`VERSION`] does. `#[derive(Archive)]` gives
//! each one an `Archived…` twin: the same value laid out in the serialized
//! bytes, which the receiver reads in place (`rkyv::access`) instead of
//! deserializing.
//!
//! - The client parses a command, converts it with `Command::from`, and sends
//!   `rkyv::to_bytes(&command)`.
//! - The server validates the bytes with `rkyv::access`, then borrows an
//!   [`ast::Command`] straight from them with `try_from`, so a `MATCH` copies
//!   no strings (#15).
//! - Replies go back as a [`Response`], and the client prints its archived
//!   form, which renders like the server console's output.

use std::fmt;

use rkyv::{Archive, Deserialize, Serialize};

use crate::core::assignment::{KeyValueRef, ValueRef};
use crate::core::commands::ast;
use crate::core::commands::error::CommandError;
use crate::core::document::{
    Document, write_documents, write_fields, write_inserted,
};

/// Starts a connection, so a client and server can tell they speak this
/// protocol before exchanging anything else.
pub const MAGIC: [u8; 4] = *b"RUMP";

/// rkyv's format isn't self-describing: both sides must use these exact
/// types. Bump this whenever one changes, or when rkyv is upgraded.
pub const VERSION: u16 = 1;

#[derive(Archive, Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum Value {
    String(String),
    Integer(i64),
}

/// One `key=value` of a document or an assignment.
#[derive(Archive, Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub key: String,
    pub value: Value,
}

/// See [`ast::Projection`].
#[derive(Archive, Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum Projection {
    Document(String),
    Assignment(String),
}

/// See [`ast::Command`].
#[derive(Archive, Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// The expression stays text: the server parses and normalizes it.
    Insert { expr: String, document: Vec<Field> },
    Match {
        assignment: Vec<Field>,
        projection: Option<Vec<Projection>>,
    },
}

/// The result of one [`Command`].
#[derive(Archive, Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum Response {
    /// How many conjunctions the expression expanded to.
    Inserted(u64),
    /// The matched documents, each as its fields in order.
    Documents(Vec<Vec<Field>>),
    /// Why the command failed, e.g. an invalid expression.
    Error(String),
}

// ---- Sending: from the parser's types --------------------------------------

impl From<ValueRef<'_>> for Value {
    fn from(value: ValueRef<'_>) -> Self {
        match value {
            ValueRef::String(s) => Value::String(s.to_string()),
            ValueRef::Integer(i) => Value::Integer(i),
        }
    }
}

impl Field {
    pub fn new(key: &str, value: ValueRef<'_>) -> Self {
        Self {
            key: key.to_string(),
            value: value.into(),
        }
    }
}

impl From<&Document> for Vec<Field> {
    fn from(document: &Document) -> Self {
        let fields = document.fields().iter();
        fields.map(|(k, v)| Field::new(k, v.as_ref())).collect()
    }
}

impl From<&ast::Projection<'_>> for Projection {
    fn from(projection: &ast::Projection<'_>) -> Self {
        match *projection {
            ast::Projection::Document(key) => Projection::Document(key.into()),
            ast::Projection::Assignment(key) => {
                Projection::Assignment(key.into())
            }
        }
    }
}

/// What the client sends for a command it parsed.
impl From<&ast::Command<'_>> for Command {
    fn from(command: &ast::Command<'_>) -> Self {
        match command {
            ast::Command::Insert { expr, document } => Command::Insert {
                expr: expr.to_string(),
                document: document.into(),
            },
            ast::Command::Match {
                assignment,
                projection,
            } => Command::Match {
                assignment: assignment
                    .iter()
                    .map(|kv| Field::new(kv.key, kv.value))
                    .collect(),
                projection: projection
                    .as_ref()
                    .map(|ps| ps.iter().map(Projection::from).collect()),
            },
        }
    }
}

// ---- Receiving: borrowed from the archived bytes ----------------------------

impl<'a> From<&'a ArchivedValue> for ValueRef<'a> {
    fn from(value: &'a ArchivedValue) -> Self {
        match value {
            ArchivedValue::String(s) => ValueRef::String(s.as_str()),
            ArchivedValue::Integer(i) => ValueRef::Integer(i.to_native()),
        }
    }
}

impl ArchivedField {
    fn as_ref(&self) -> (&str, ValueRef<'_>) {
        (self.key.as_str(), (&self.value).into())
    }
}

impl<'a> From<&'a ArchivedProjection> for ast::Projection<'a> {
    fn from(projection: &'a ArchivedProjection) -> Self {
        match projection {
            ArchivedProjection::Document(key) => {
                ast::Projection::Document(key.as_str())
            }
            ArchivedProjection::Assignment(key) => {
                ast::Projection::Assignment(key.as_str())
            }
        }
    }
}

/// What the server runs: borrows every key, value and projection from the
/// received bytes. Only an `INSERT`'s document is copied, since the engine
/// stores it. Fails if that document repeats a key, which the client's
/// parser would have rejected; the bytes aren't trusted to come from it.
impl<'a> TryFrom<&'a ArchivedCommand> for ast::Command<'a> {
    type Error = CommandError;

    fn try_from(command: &'a ArchivedCommand) -> Result<Self, CommandError> {
        Ok(match command {
            ArchivedCommand::Insert { expr, document } => {
                let fields = document.iter().map(|f| {
                    let (key, value) = f.as_ref();
                    (key.to_string(), value.to_owned())
                });
                ast::Command::Insert {
                    expr: expr.as_str(),
                    document: Document::new(fields.collect())
                        .map_err(CommandError::DuplicateField)?,
                }
            }
            ArchivedCommand::Match {
                assignment,
                projection,
            } => ast::Command::Match {
                assignment: assignment
                    .iter()
                    .map(|f| {
                        let (key, value) = f.as_ref();
                        KeyValueRef { key, value }
                    })
                    .collect(),
                projection: projection
                    .as_ref()
                    .map(|ps| ps.iter().map(ast::Projection::from).collect()),
            },
        })
    }
}

/// An archived document's fields, printed like a [`Document`].
struct ArchivedDocument<'a>(&'a [ArchivedField]);

impl fmt::Display for ArchivedDocument<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_fields(f, self.0.iter().map(ArchivedField::as_ref))
    }
}

/// Prints a received reply exactly as the server's console prints the same
/// result, errors included.
impl fmt::Display for ArchivedResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ArchivedResponse::Inserted(n) => write_inserted(f, n.to_native()),
            ArchivedResponse::Documents(docs) => write_documents(
                f,
                docs.iter().map(|doc| ArchivedDocument(doc.as_slice())),
            ),
            ArchivedResponse::Error(message) => {
                write!(f, "error: {}", message.as_str())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use rkyv::rancor::Error;

    use super::*;
    use crate::core::commands::grammar::CommandParser;

    /// Parses `text`, sends it as the client would, and receives it as the
    /// server would.
    fn round_trip(text: &str) {
        let parsed = CommandParser::new().parse_str(text).expect("parses");
        let bytes = rkyv::to_bytes::<Error>(&Command::from(&parsed)).unwrap();
        let archived = rkyv::access::<ArchivedCommand, Error>(&bytes).unwrap();
        let received = ast::Command::try_from(archived).expect("valid");
        assert_eq!(received, parsed, "{text}");
    }

    #[test]
    fn insert_round_trips() {
        round_trip(
            "INSERT city IN {'NYC', 'ATL'} AND age=25 MATCHING {id=3, city='NYC'}",
        );
    }

    #[test]
    fn match_round_trips() {
        round_trip("MATCH {city='NYC' age=25 tag='a' tag='b'}");
        round_trip("MATCH {age=9223372036854775807}");
        round_trip("MATCH {}");
    }

    #[test]
    fn match_with_projection_round_trips() {
        round_trip("MATCH {city='NYC' age=25} | {&id, $age}");
    }

    /// The parser rejects a repeated document key, but the server doesn't
    /// trust the bytes to come from the parser.
    #[test]
    fn insert_with_repeated_field_is_rejected() {
        let command = Command::Insert {
            expr: "a=1".to_string(),
            document: vec![
                Field::new("id", ValueRef::Integer(1)),
                Field::new("id", ValueRef::Integer(2)),
            ],
        };
        let bytes = rkyv::to_bytes::<Error>(&command).unwrap();
        let archived = rkyv::access::<ArchivedCommand, Error>(&bytes).unwrap();
        assert_eq!(
            ast::Command::try_from(archived),
            Err(CommandError::DuplicateField("id".to_string()))
        );
    }

    /// Bytes that aren't an archived command fail validation instead of
    /// being read.
    #[test]
    fn garbage_fails_validation() {
        let mut bytes = rkyv::util::AlignedVec::<16>::new();
        bytes.extend_from_slice(&[0xff; 7]);
        assert!(rkyv::access::<ArchivedCommand, Error>(&bytes).is_err());
    }

    #[test]
    fn archived_response_prints_like_the_console() {
        let response = Response::Documents(vec![
            vec![
                Field::new("id", ValueRef::Integer(3)),
                Field::new("age", ValueRef::Integer(25)),
            ],
            vec![Field::new("city", ValueRef::String("NYC"))],
        ]);
        let bytes = rkyv::to_bytes::<Error>(&response).unwrap();
        let archived = rkyv::access::<ArchivedResponse, Error>(&bytes).unwrap();
        assert_eq!(
            archived.to_string(),
            "<<[\n    {id=3, age=25}\n    {city='NYC'}\n]"
        );

        for (response, printed) in [
            (Response::Inserted(2), "<<inserted 2 conjunction(s)"),
            (
                Response::Error("invalid expression: x".to_string()),
                "error: invalid expression: x",
            ),
        ] {
            let bytes = rkyv::to_bytes::<Error>(&response).unwrap();
            let archived =
                rkyv::access::<ArchivedResponse, Error>(&bytes).unwrap();
            assert_eq!(archived.to_string(), printed);
        }
    }
}
