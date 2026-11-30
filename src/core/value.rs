//! Field values, shared by assignments, documents and expressions.

use std::fmt;
use std::hash::{Hash, Hasher};

use crate::core::decimal::Decimal;
use crate::core::schema::Type;

/// Equality is structural, so `Integer(3)` and `String("3")` are different
/// posting keys, as are `Boolean(true)` and `Integer(1)`. The `Ord` is only
/// for canonical ordering.
///
/// Hashes as its [`ValueRef`], so the two can find each other in a map.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum Value {
    String(String),
    Integer(i64),
    /// `TRUE` or `FALSE`.
    Boolean(bool),
    /// `12.5`, as written. In a document it stays one; in a term or a
    /// `MATCH` only until it's bound to a field: the index stores a decimal
    /// field's values as `Integer`s, in units of its scale.
    Decimal(Decimal),
}

impl Value {
    pub fn as_ref(&self) -> ValueRef<'_> {
        match self {
            Value::String(s) => ValueRef::String(s),
            Value::Integer(i) => ValueRef::Integer(*i),
            Value::Boolean(b) => ValueRef::Boolean(*b),
            Value::Decimal(d) => ValueRef::Decimal(*d),
        }
    }
}

impl Hash for Value {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_ref().hash(state);
    }
}

/// A borrowed [`Value`], e.g. one pointing into the text of a `MATCH`.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum ValueRef<'a> {
    String(&'a str),
    Integer(i64),
    Boolean(bool),
    Decimal(Decimal),
}

/// By hand, so it's inlined: with three variants the derived impl wasn't,
/// and every posting key `insert` hashed paid for a call (+16% instructions
/// on `build_index`). A tag byte, then the value.
impl Hash for ValueRef<'_> {
    #[inline(always)]
    fn hash<H: Hasher>(&self, state: &mut H) {
        match *self {
            ValueRef::String(s) => {
                state.write_u8(0);
                s.hash(state);
            }
            ValueRef::Integer(i) => {
                state.write_u8(1);
                state.write_i64(i);
            }
            ValueRef::Boolean(b) => {
                state.write_u8(2);
                state.write_u8(u8::from(b));
            }
            // By value, as `Decimal`'s equality: `12.5` and `12.50` alike.
            ValueRef::Decimal(d) => {
                let (digits, places) = d.key();
                state.write_u8(3);
                state.write_i64(digits);
                state.write_u8(places);
            }
        }
    }
}

impl ValueRef<'_> {
    pub fn ty(&self) -> Type {
        match self {
            ValueRef::String(_) => Type::String,
            ValueRef::Integer(_) => Type::Integer,
            ValueRef::Boolean(_) => Type::Boolean,
            // Its own places, as a scale: the field it adds needs them.
            ValueRef::Decimal(d) => Type::Decimal { scale: d.places() },
        }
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

impl From<bool> for ValueRef<'_> {
    fn from(b: bool) -> Self {
        ValueRef::Boolean(b)
    }
}

impl From<Decimal> for ValueRef<'_> {
    fn from(d: Decimal) -> Self {
        ValueRef::Decimal(d)
    }
}

impl ValueRef<'_> {
    pub fn to_owned(self) -> Value {
        match self {
            ValueRef::String(s) => Value::String(s.to_string()),
            ValueRef::Integer(i) => Value::Integer(i),
            ValueRef::Boolean(b) => Value::Boolean(b),
            ValueRef::Decimal(d) => Value::Decimal(d),
        }
    }
}

/// Renders in query syntax: strings single-quoted, booleans as `TRUE` and
/// `FALSE`, decimals as written (`12.5`, `12.50`).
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
            ValueRef::Boolean(true) => f.write_str("TRUE"),
            ValueRef::Boolean(false) => f.write_str("FALSE"),
            ValueRef::Decimal(d) => d.fmt(f),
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

impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Value::Boolean(b)
    }
}

impl From<Decimal> for Value {
    fn from(d: Decimal) -> Self {
        Value::Decimal(d)
    }
}

#[cfg(test)]
mod tests {
    use std::hash::BuildHasher;

    use super::*;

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

    /// `TRUE` is neither `1` nor `'TRUE'`, and prints as written.
    #[test]
    fn booleans_are_their_own_values() {
        let hasher = foldhash::fast::FixedState::default();
        let t = Value::Boolean(true);
        assert_eq!(
            hasher.hash_one(&t),
            hasher.hash_one(ValueRef::Boolean(true))
        );
        assert_ne!(t.as_ref(), ValueRef::Integer(1));
        assert_ne!(t.as_ref(), ValueRef::String("TRUE"));
        assert_eq!(t.as_ref().ty(), Type::Boolean);
        assert_eq!(
            [Value::Boolean(true), Value::Boolean(false)]
                .map(|v| v.to_string()),
            ["TRUE", "FALSE"]
        );
    }
}
