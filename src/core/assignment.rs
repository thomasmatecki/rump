//! The input side of a match: attributes describing one event or document.
//!
//! A key-value pair comes owned or borrowed, as `std::os::fd` has `OwnedFd`
//! and `BorrowedFd`, and [`AsKeyValue`] views either as borrowed. Keys are
//! field names unless a type parameter says otherwise.

use std::borrow::Borrow;
use std::hash::{Hash, Hasher};

use crate::core::value::{Value, ValueRef};

/// Views a key-value pair, owned or borrowed, as a [`BorrowedKeyValue`].
/// Queries take any `AsKeyValue` whose [`Key`](Self::Key) the index's key
/// type borrows as, so an index keyed by `String` takes a parsed `MATCH`'s
/// `&str` keys without copying them.
pub trait AsKeyValue {
    type Key: ?Sized;

    fn as_key_value(&self) -> BorrowedKeyValue<'_, Self::Key>;
}

/// A key-value to look up in a map keyed by [`OwnedKeyValue<K>`], viewed
/// with its key as a `Q` that `K` borrows as. The map's key borrows as a
/// `dyn Probe<Q>`, so a lookup needn't allocate an `OwnedKeyValue`.
///
/// Separate from [`AsKeyValue`] because an owned key-value must probe as
/// every `Q` its key borrows as (`String` as `str`), while a query's pairs
/// must name one `Key`, for the index to know which.
pub(crate) trait Probe<Q: ?Sized> {
    fn probe(&self) -> BorrowedKeyValue<'_, Q>;
}

// `Borrow` requires the owned and borrowed forms to compare and hash alike,
// so these and `OwnedKeyValue`'s impls all compare and hash the key as the
// borrowed form, then the value as a `ValueRef`.
impl<Q: ?Sized + PartialEq> PartialEq for dyn Probe<Q> + '_ {
    fn eq(&self, other: &Self) -> bool {
        self.probe() == other.probe()
    }
}

impl<Q: ?Sized + Eq> Eq for dyn Probe<Q> + '_ {}

impl<Q: ?Sized + Hash> Hash for dyn Probe<Q> + '_ {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.probe().hash(state);
    }
}

/// An owned attribute; the key of a posting list. A parsed `MATCH` holds
/// [`BorrowedKeyValue`]s instead.
///
/// Compares and hashes as its [`BorrowedKeyValue`], so a map keyed by
/// `OwnedKeyValue<K>` can be searched with a borrowed one, through
/// `Probe`.
#[derive(Debug, Clone)]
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

impl<K: Borrow<Q>, Q: ?Sized> Probe<Q> for OwnedKeyValue<K> {
    fn probe(&self) -> BorrowedKeyValue<'_, Q> {
        BorrowedKeyValue {
            key: self.key.borrow(),
            value: self.value.as_ref(),
        }
    }
}

impl<'a, K, Q> Borrow<dyn Probe<Q> + 'a> for OwnedKeyValue<K>
where
    K: Borrow<Q> + 'a,
    Q: ?Sized + 'a,
{
    fn borrow(&self) -> &(dyn Probe<Q> + 'a) {
        self
    }
}

impl<K: PartialEq> PartialEq for OwnedKeyValue<K> {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key && self.value == other.value
    }
}

impl<K: Eq> Eq for OwnedKeyValue<K> {}

/// As [`BorrowedKeyValue`]'s derived `Hash`, which `Borrow` relies on; `K`
/// hashes as any `Q` it borrows as.
impl<K: Hash> Hash for OwnedKeyValue<K> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key.hash(state);
        self.value.as_ref().hash(state);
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

impl<Q: ?Sized> Probe<Q> for BorrowedKeyValue<'_, Q> {
    fn probe(&self) -> BorrowedKeyValue<'_, Q> {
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

/// The attributes a `MATCH` tests stored expressions against, borrowed from
/// the command. An attribute may repeat with several values; the index
/// merges them into one match line, so the attribute counts once.
pub type Assignment<'a> = [BorrowedKeyValue<'a>];

#[cfg(test)]
mod tests {
    use std::hash::BuildHasher;

    use super::*;

    /// `Borrow` lookups only work if both forms hash and compare alike.
    #[test]
    fn borrowed_key_value_hashes_and_compares_like_owned() {
        let hasher = foldhash::fast::FixedState::default();
        let value = Value::String("NY".to_string());
        let owned = OwnedKeyValue::new("state", value.clone());
        let borrowed: &dyn Probe<str> = &BorrowedKeyValue {
            key: "state",
            value: value.as_ref(),
        };

        assert_eq!(hasher.hash_one(&owned), hasher.hash_one(borrowed));
        assert!(Borrow::<dyn Probe<str>>::borrow(&owned) == borrowed);
        let other: &dyn Probe<str> = &BorrowedKeyValue {
            key: "state",
            value: ValueRef::Integer(1),
        };
        assert!(Borrow::<dyn Probe<str>>::borrow(&owned) != other);
    }
}
