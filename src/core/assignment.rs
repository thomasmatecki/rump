//! The input side of a match: attributes describing one event or document.

use std::borrow::Borrow;
use std::hash::{Hash, Hasher};

use crate::core::value::{Value, ValueRef};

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
}
