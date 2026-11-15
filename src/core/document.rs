//! What an `INSERT` stores against an expression and a `MATCH` returns.

use std::fmt;

use crate::core::value::{Value, ValueRef};

/// Field order is kept as written, for display. Keys are unique.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    fields: Vec<(String, Value)>,
}

impl Document {
    /// Fails with the first repeated key.
    pub fn new(fields: Vec<(String, Value)>) -> Result<Self, DuplicateField> {
        for (i, (key, _)) in fields.iter().enumerate() {
            if fields[..i].iter().any(|(k, _)| k == key) {
                return Err(DuplicateField(key.clone()));
            }
        }
        Ok(Self { fields })
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.fields.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// In the order written.
    pub fn fields(&self) -> &[(String, Value)] {
        &self.fields
    }
}

/// A document repeats a field; holds its key.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("document repeats field {0}")]
pub struct DuplicateField(pub String);

/// Renders in query syntax: `{id=3, city='NYC'}`.
impl fmt::Display for Document {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let fields = self.fields.iter().map(|(k, v)| (k.as_str(), v.as_ref()));
        write_fields(f, fields)
    }
}

/// A document's fields in query syntax.
pub(crate) fn write_fields<'a>(
    f: &mut fmt::Formatter<'_>,
    fields: impl IntoIterator<Item = (&'a str, ValueRef<'a>)>,
) -> fmt::Result {
    write!(f, "{{")?;
    for (i, (key, value)) in fields.into_iter().enumerate() {
        if i > 0 {
            write!(f, ", ")?;
        }
        write!(f, "{key}={value}")?;
    }
    write!(f, "}}")
}

/// A `MATCH`'s result: `<<[`, one document per line, `]`. Shared by the
/// server's console and the client, so both print the same thing.
pub(crate) fn write_documents<D: fmt::Display>(
    f: &mut fmt::Formatter<'_>,
    docs: impl IntoIterator<Item = D>,
) -> fmt::Result {
    writeln!(f, "<<[")?;
    for doc in docs {
        writeln!(f, "    {doc}")?;
    }
    write!(f, "]")
}

/// An `INSERT`'s result.
pub(crate) fn write_inserted(
    f: &mut fmt::Formatter<'_>,
    conjunctions: impl fmt::Display,
) -> fmt::Result {
    write!(f, "<<inserted {conjunctions} conjunction(s)")
}
