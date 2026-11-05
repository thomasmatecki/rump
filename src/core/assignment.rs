//! The input side of a match: attributes describing one event or document.

use std::borrow::Borrow;
use std::fmt;
use std::hash::{Hash, Hasher};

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
///
/// Equality and hashing match [`AsKeyValue`]'s, so a map keyed by
/// `KeyValue` can be searched with a borrowed `(&str, &Value)`.
#[derive(Debug, Clone)]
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

/// A key-value pair, owned or borrowed. A map keyed by [`KeyValue`] can be
/// searched with a `&dyn AsKeyValue`, so a lookup by `(&str, &Value)`
/// needn't allocate a `KeyValue` first.
pub trait AsKeyValue {
    fn key(&self) -> &str;
    fn value(&self) -> &Value;
}

impl AsKeyValue for KeyValue {
    fn key(&self) -> &str {
        &self.key
    }

    fn value(&self) -> &Value {
        &self.value
    }
}

impl AsKeyValue for (&str, &Value) {
    fn key(&self) -> &str {
        self.0
    }

    fn value(&self) -> &Value {
        self.1
    }
}

impl<'a> Borrow<dyn AsKeyValue + 'a> for KeyValue {
    fn borrow(&self) -> &(dyn AsKeyValue + 'a) {
        self
    }
}

// `Borrow` requires the owned and borrowed forms to compare and hash alike,
// so these match `KeyValue`'s impls below.
impl PartialEq for dyn AsKeyValue + '_ {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key() && self.value() == other.value()
    }
}

impl Eq for dyn AsKeyValue + '_ {}

impl Hash for dyn AsKeyValue + '_ {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key().hash(state);
        self.value().hash(state);
    }
}

impl PartialEq for KeyValue {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key && self.value == other.value
    }
}

impl Eq for KeyValue {}

impl Hash for KeyValue {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key.as_str().hash(state);
        self.value.hash(state);
    }
}

/// The attributes being matched against stored conjunctions. A key may repeat
/// to express a multi-valued attribute; see
/// [`MatchLine::merged`](crate::core::index::match_list::MatchLine::merged).
pub type Assignment = Vec<KeyValue>;

#[cfg(test)]
mod tests {
    use std::hash::BuildHasher;

    use super::*;

    /// `Borrow` lookups only work if both forms hash and compare alike.
    #[test]
    fn borrowed_key_value_hashes_and_compares_like_owned() {
        let hasher = foldhash::fast::FixedState::default();
        let value = Value::String("NY".to_string());
        let owned = KeyValue::new("state", value.clone());
        let borrowed: &dyn AsKeyValue = &("state", &value);

        assert_eq!(hasher.hash_one(&owned), hasher.hash_one(borrowed));
        assert!(Borrow::<dyn AsKeyValue>::borrow(&owned) == borrowed);
        let other: &dyn AsKeyValue = &("state", &Value::Integer(1));
        assert!(Borrow::<dyn AsKeyValue>::borrow(&owned) != other);
    }
}
