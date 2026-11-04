//! The input side of a match: attributes describing one event or document.

use std::fmt;

/// Equality is structural, so `Integer(3)` and `String("3")` are different
/// posting keys. The `Ord` is only for canonical ordering.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
pub enum Value {
    String(String),
    Integer(i64),
    //    Float(f64),
    //    Boolean(bool),
}

/// Renders in query syntax: strings single-quoted.
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::String(s) => write!(f, "'{s}'"),
            Value::Integer(i) => write!(f, "{i}"),
        }
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Value::String(s.to_string())
    }
}

impl From<i64> for Value {
    fn from(n: i64) -> Self {
        Value::Integer(n)
    }
}

/// One attribute of an [`Assignment`]; also the key of a posting list.
#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub struct KeyValue {
    key: String,
    value: Value,
}

impl KeyValue {
    pub fn new(key: &str, value: Value) -> Self {
        Self {
            key: key.to_string(),
            value,
        }
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn value(&self) -> &Value {
        &self.value
    }
}

/// The attributes being matched against stored conjunctions. A key may repeat
/// to express a multi-valued attribute; see
/// [`MatchLine::merged`](crate::core::index::match_list::MatchLine::merged).
pub type Assignment = Vec<KeyValue>;
