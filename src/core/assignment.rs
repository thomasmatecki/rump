//! The input side of a match: attributes describing one event or document.
//!
//! A key-value pair comes owned or borrowed, as `std::os::fd` has `OwnedFd`
//! and `BorrowedFd`, and [`AsKeyValue`] views either as borrowed. Keys are
//! field names unless a type parameter says otherwise.

use crate::core::value::{Value, ValueRef};

/// Views a key-value pair, owned or borrowed, as a [`BorrowedKeyValue`].
/// Queries take any `AsKeyValue` whose [`Key`](Self::Key) the index's key
/// type borrows as, so an index keyed by `String` takes a parsed `MATCH`'s
/// `&str` keys without copying them.
pub trait AsKeyValue {
    type Key: ?Sized;

    fn as_key_value(&self) -> BorrowedKeyValue<'_, Self::Key>;
}

/// An owned attribute. A parsed `MATCH` holds [`BorrowedKeyValue`]s
/// instead.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OwnedKeyValue<K = String> {
    key: K,
    value: Value,
}

impl OwnedKeyValue {
    pub fn new(key: &str, value: Value) -> Self {
        Self::from_parts(key.to_string(), value)
    }
}

impl<K> OwnedKeyValue<K> {
    pub fn from_parts(key: K, value: Value) -> Self {
        Self { key, value }
    }

    pub fn key(&self) -> &K {
        &self.key
    }

    pub fn value(&self) -> &Value {
        &self.value
    }
}

impl<K> AsKeyValue for OwnedKeyValue<K> {
    type Key = K;

    fn as_key_value(&self) -> BorrowedKeyValue<'_, K> {
        BorrowedKeyValue {
            key: &self.key,
            value: self.value.as_ref(),
        }
    }
}

/// A borrowed key-value pair: one attribute of a parsed `MATCH`, pointing
/// into its text, or a view of an [`OwnedKeyValue`].
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct BorrowedKeyValue<'a, Q: ?Sized = str> {
    pub key: &'a Q,
    pub value: ValueRef<'a>,
}

// By hand: deriving would require `Q: Clone`, which `str` isn't.
impl<Q: ?Sized> Clone for BorrowedKeyValue<'_, Q> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Q: ?Sized> Copy for BorrowedKeyValue<'_, Q> {}

impl<Q: ?Sized> AsKeyValue for BorrowedKeyValue<'_, Q> {
    type Key = Q;

    fn as_key_value(&self) -> BorrowedKeyValue<'_, Q> {
        *self
    }
}

/// A key held by value with a borrowed value, as a space builds when it
/// replaces a parsed `MATCH`'s field names with ids, which have nothing to
/// borrow from.
impl<K> AsKeyValue for (K, ValueRef<'_>) {
    type Key = K;

    fn as_key_value(&self) -> BorrowedKeyValue<'_, K> {
        BorrowedKeyValue {
            key: &self.0,
            value: self.1,
        }
    }
}
