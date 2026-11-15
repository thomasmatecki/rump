//! The input side of a match: attributes describing one event or document.
//!
//! A key-value pair comes owned or borrowed, as `std::os::fd` has `OwnedFd`
//! and `BorrowedFd`, and [`AsKeyValue`] views either as borrowed. Keys are
//! field names unless a type parameter says otherwise.

use std::borrow::Borrow;

use hashbrown::Equivalent;

use crate::core::value::{Value, ValueRef};

/// Views a key-value pair, owned or borrowed, as a [`BorrowedKeyValue`].
/// Queries take any `AsKeyValue` whose [`Key`](Self::Key) the index's key
/// type borrows as, so an index keyed by `String` takes a parsed `MATCH`'s
/// `&str` keys without copying them.
pub trait AsKeyValue {
    type Key: ?Sized;

    fn as_key_value(&self) -> BorrowedKeyValue<'_, Self::Key>;
}

/// An owned attribute; the key of a posting list. A parsed `MATCH` holds
/// [`BorrowedKeyValue`]s instead.
///
/// Hashes as its [`BorrowedKeyValue`]: the key hashes as whatever it
/// borrows as (`Borrow`'s contract), and a [`Value`] hashes as its
/// [`ValueRef`]. That is what lets a map keyed by `OwnedKeyValue` be
/// searched with a borrowed pair; see the [`Equivalent`] impl below.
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

/// Lets a `hashbrown` map keyed by `OwnedKeyValue<K>` be searched with a
/// borrowed pair whose key is any `Q` that `K` borrows as (`String` as
/// `str`), so a lookup allocates nothing. Equal pairs must hash alike,
/// which [`OwnedKeyValue`]'s `Hash` arranges.
impl<K: Borrow<Q>, Q: ?Sized + Eq> Equivalent<OwnedKeyValue<K>>
    for BorrowedKeyValue<'_, Q>
{
    fn equivalent(&self, owned: &OwnedKeyValue<K>) -> bool {
        self.key == owned.key.borrow() && self.value == owned.value.as_ref()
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

#[cfg(test)]
mod tests {
    use std::hash::BuildHasher;

    use super::*;

    /// A map lookup through `Equivalent` only works if both forms hash and
    /// compare alike.
    #[test]
    fn borrowed_key_value_hashes_and_compares_like_owned() {
        let hasher = foldhash::fast::FixedState::default();
        let value = Value::String("NY".to_string());
        let owned = OwnedKeyValue::new("state", value.clone());
        let borrowed = BorrowedKeyValue {
            key: "state",
            value: value.as_ref(),
        };

        assert_eq!(hasher.hash_one(&owned), hasher.hash_one(borrowed));
        assert!(borrowed.equivalent(&owned));
        let other = BorrowedKeyValue {
            key: "state",
            value: ValueRef::Integer(1),
        };
        assert!(!other.equivalent(&owned));
    }
}
