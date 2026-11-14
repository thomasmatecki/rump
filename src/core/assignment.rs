//! The input side of a match: attributes describing one event or document.

use std::borrow::Borrow;
use std::fmt;
use std::hash::{Hash, Hasher};

/// Equality is structural, so `Integer(3)` and `String("3")` are different
/// posting keys. The `Ord` is only for canonical ordering.
///
/// Hashes as its [`ValueRef`], so the two can find each other in a map.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum Value {
    String(String),
    Integer(i64),
    //    Float(f64),
    //    Boolean(bool),
}

/// A borrowed [`Value`], e.g. one pointing into the text of a `MATCH`.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
pub enum ValueRef<'a> {
    String(&'a str),
    Integer(i64),
}

impl Value {
    pub fn as_ref(&self) -> ValueRef<'_> {
        match self {
            Value::String(s) => ValueRef::String(s),
            Value::Integer(i) => ValueRef::Integer(*i),
        }
    }

    pub fn attribute_type(&self) -> AttributeType {
        match self {
            Value::Integer(_) => AttributeType::Integer,
            Value::String(_) => AttributeType::String,
        }
    }
}

/// The type of an attribute's values. In an expression each attribute has
/// exactly one: the parser rejects an attribute compared with no values, or
/// with values of both types.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum AttributeType {
    Integer,
    String,
}

impl Hash for Value {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_ref().hash(state);
    }
}

impl<'a> From<&'a str> for ValueRef<'a> {
    fn from(s: &'a str) -> Self {
        ValueRef::String(s)
    }
}

impl From<i64> for ValueRef<'_> {
    fn from(n: i64) -> Self {
        ValueRef::Integer(n)
    }
}

impl ValueRef<'_> {
    pub fn to_owned(self) -> Value {
        match self {
            ValueRef::String(s) => Value::String(s.to_string()),
            ValueRef::Integer(i) => Value::Integer(i),
        }
    }
}

/// Renders in query syntax: strings single-quoted.
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_ref().fmt(f)
    }
}

/// Like [`Value`]'s.
impl fmt::Display for ValueRef<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValueRef::String(s) => write!(f, "'{s}'"),
            ValueRef::Integer(i) => write!(f, "{i}"),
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

/// An owned attribute; the key of a posting list. A parsed `MATCH` holds
/// [`KeyValueRef`]s instead.
///
/// Equality and hashing match [`AsKeyValue`]'s, so a map keyed by
/// `KeyValue` can be searched with a [`KeyValueRef`] or a `(&str, &Value)`.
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

/// A borrowed [`KeyValue`]: one attribute of a parsed `MATCH`, pointing
/// into its text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyValueRef<'a> {
    pub key: &'a str,
    pub value: ValueRef<'a>,
}

/// A key-value pair, owned or borrowed. A map keyed by [`KeyValue`] can be
/// searched with a `&dyn AsKeyValue`, so a lookup needn't allocate a
/// `KeyValue` first. Queries take any `AsKeyValue`.
pub trait AsKeyValue {
    fn key(&self) -> &str;
    fn value(&self) -> ValueRef<'_>;
}

impl AsKeyValue for KeyValue {
    fn key(&self) -> &str {
        &self.key
    }

    fn value(&self) -> ValueRef<'_> {
        self.value.as_ref()
    }
}

impl AsKeyValue for KeyValueRef<'_> {
    fn key(&self) -> &str {
        self.key
    }

    fn value(&self) -> ValueRef<'_> {
        self.value
    }
}

impl AsKeyValue for (&str, &Value) {
    fn key(&self) -> &str {
        self.0
    }

    fn value(&self) -> ValueRef<'_> {
        self.1.as_ref()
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

/// The attributes a `MATCH` tests stored expressions against, borrowed from
/// the command. An attribute may repeat with several values; the index
/// merges them into one match line, so the attribute counts once.
pub type Assignment<'a> = [KeyValueRef<'a>];

/// An owned [`Assignment`], as `PathBuf` is to `Path`: what the command
/// parser builds. It derefs to the slice, so `&AssignmentBuf` passes as
/// `&Assignment`.
pub type AssignmentBuf<'a> = Vec<KeyValueRef<'a>>;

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

        let parsed: &dyn AsKeyValue = &KeyValueRef {
            key: "state",
            value: ValueRef::String("NY"),
        };
        assert_eq!(hasher.hash_one(&owned), hasher.hash_one(parsed));
        assert!(Borrow::<dyn AsKeyValue>::borrow(&owned) == parsed);
    }

    /// A string and an integer that print alike are still different values.
    #[test]
    fn borrowed_value_keeps_its_variant() {
        let hasher = foldhash::fast::FixedState::default();
        let int = Value::Integer(3);
        assert_eq!(
            hasher.hash_one(&int),
            hasher.hash_one(ValueRef::Integer(3))
        );
        assert_ne!(int.as_ref(), ValueRef::String("3"));
        assert_eq!(ValueRef::String("3").to_owned(), Value::from("3"));
    }
}
