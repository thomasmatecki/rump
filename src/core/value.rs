//! Attribute values, shared by assignments, documents and expressions.

use std::fmt;
use std::hash::{Hash, Hasher};

use crate::core::schema::{Type, TypeError};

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
#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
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

    pub fn ty(&self) -> Type {
        match self {
            Value::String(_) => Type::String,
            Value::Integer(_) => Type::Integer,
        }
    }

    /// Explicit conversion, cty-style: integer -> string always works,
    /// string -> integer only if it parses.
    pub fn convert(self, target: Type) -> Result<Value, TypeError> {
        match (self, target) {
            (v, t) if v.ty() == t => Ok(v),
            (Value::Integer(i), Type::String) => {
                Ok(Value::String(i.to_string()))
            }
            (Value::String(s), Type::Integer) => match s.parse() {
                Ok(i) => Ok(Value::Integer(i)),
                Err(_) => Err(TypeError::Convert { value: s, target }),
            },
            _ => unreachable!(),
        }
    }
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

    #[test]
    fn converts_between_types() {
        assert_eq!(
            Value::Integer(3).convert(Type::String),
            Ok(Value::from("3"))
        );
        assert_eq!(
            Value::from("3").convert(Type::Integer),
            Ok(Value::Integer(3))
        );
        assert_eq!(
            Value::from("x").convert(Type::Integer),
            Err(TypeError::Convert {
                value: "x".to_string(),
                target: Type::Integer
            })
        );
    }
}
