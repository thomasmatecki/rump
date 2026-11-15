//! The input side of a match: attributes describing one event or document.
//!
//! A key-value pair comes owned or borrowed, as `std::os::fd` has `OwnedFd`
//! and `BorrowedFd`, and [`AsKeyValue`] views either as borrowed.

use std::borrow::Borrow;
use std::hash::{Hash, Hasher};

use crate::core::value::{Value, ValueRef};

/// Views a key-value pair, owned or borrowed, as a [`BorrowedKeyValue`].
/// A map keyed by [`OwnedKeyValue`] can be searched with a
/// `&dyn AsKeyValue`, so a lookup needn't allocate one first. Queries take
/// any `AsKeyValue`.
pub trait AsKeyValue {
    fn as_key_value(&self) -> BorrowedKeyValue<'_>;
}

// `Borrow` requires the owned and borrowed forms to compare and hash alike,
// so these and `OwnedKeyValue`'s impls all defer to `BorrowedKeyValue`.
impl PartialEq for dyn AsKeyValue + '_ {
    fn eq(&self, other: &Self) -> bool {
        self.as_key_value() == other.as_key_value()
    }
}

impl Eq for dyn AsKeyValue + '_ {}

impl Hash for dyn AsKeyValue + '_ {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_key_value().hash(state);
    }
}

/// An owned attribute; the key of a posting list. A parsed `MATCH` holds
/// [`BorrowedKeyValue`]s instead.
///
/// Compares and hashes as its [`BorrowedKeyValue`], so a map keyed by
/// `OwnedKeyValue` can be searched with any `&dyn AsKeyValue`.
#[derive(Debug, Clone)]
pub struct OwnedKeyValue {
    key: String,
    value: Value,
}

impl OwnedKeyValue {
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

impl AsKeyValue for OwnedKeyValue {
    fn as_key_value(&self) -> BorrowedKeyValue<'_> {
        BorrowedKeyValue {
            key: &self.key,
            value: self.value.as_ref(),
        }
    }
}

impl<'a> Borrow<dyn AsKeyValue + 'a> for OwnedKeyValue {
    fn borrow(&self) -> &(dyn AsKeyValue + 'a) {
        self
    }
}

impl PartialEq for OwnedKeyValue {
    fn eq(&self, other: &Self) -> bool {
        self.as_key_value() == other.as_key_value()
    }
}

impl Eq for OwnedKeyValue {}

impl Hash for OwnedKeyValue {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_key_value().hash(state);
    }
}

/// A borrowed key-value pair: one attribute of a parsed `MATCH`, pointing
/// into its text, or a view of an [`OwnedKeyValue`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BorrowedKeyValue<'a> {
    pub key: &'a str,
    pub value: ValueRef<'a>,
}

impl AsKeyValue for BorrowedKeyValue<'_> {
    fn as_key_value(&self) -> BorrowedKeyValue<'_> {
        *self
    }
}

/// The attributes a `MATCH` tests stored expressions against, borrowed from
/// the command. An attribute may repeat with several values; the index
/// merges them into one match line, so the attribute counts once.
pub type Assignment<'a> = [BorrowedKeyValue<'a>];

/// An owned [`Assignment`], as `PathBuf` is to `Path`: what the command
/// parser builds. It derefs to the slice, so `&AssignmentBuf` passes as
/// `&Assignment`.
pub type AssignmentBuf<'a> = Vec<BorrowedKeyValue<'a>>;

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
        let borrowed: &dyn AsKeyValue = &BorrowedKeyValue {
            key: "state",
            value: value.as_ref(),
        };

        assert_eq!(hasher.hash_one(&owned), hasher.hash_one(borrowed));
        assert!(Borrow::<dyn AsKeyValue>::borrow(&owned) == borrowed);
        let other: &dyn AsKeyValue = &BorrowedKeyValue {
            key: "state",
            value: ValueRef::Integer(1),
        };
        assert!(Borrow::<dyn AsKeyValue>::borrow(&owned) != other);
    }
}
