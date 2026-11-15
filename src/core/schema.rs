//! Attribute types, and the schema a space checks expressions against.

use std::collections::BTreeMap;
use std::fmt;

use crate::core::value::Value;

/// An attribute compared with values of a type other than the one it has.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum TypeError {
    /// `expected` is the type the attribute already has, `actual` the one
    /// given.
    #[error("attribute {attribute} is {expected}, not {actual}")]
    Mismatch {
        attribute: String,
        expected: Type,
        actual: Type,
    },
}

/// The type of an attribute's values. A space's schema gives each attribute
/// exactly one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Type {
    String,
    Integer,
}

/// `integer` or `string`, as error messages name it.
impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Type::String => "string",
            Type::Integer => "integer",
        })
    }
}

impl Type {
    /// The one type all of `values` have, or `None` if there are none, as
    /// in `a IN {}`. Fails on the first value whose type differs from the
    /// first value's.
    pub fn of(values: &[Value]) -> Result<Option<Type>, DifferingTypes> {
        let Some((first, rest)) = values.split_first() else {
            return Ok(None);
        };
        let first = first.ty();
        match rest.iter().map(Value::ty).find(|&ty| ty != first) {
            Some(other) => Err(DifferingTypes { first, other }),
            None => Ok(Some(first)),
        }
    }
}

/// Values of two types where one was expected, e.g. `{1, 'x'}`. Names no
/// attribute: the caller knows which one the values belong to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("values of types {first} and {other}")]
pub struct DifferingTypes {
    /// The first value's type.
    pub first: Type,
    /// The type of the first value that differs from it.
    pub other: Type,
}

/// The type of each attribute a space has accepted.
#[derive(Debug, Default)]
pub struct Schema {
    types: BTreeMap<String, Type>,
}

impl Schema {
    /// Each attribute and its type, by name.
    pub fn iter(&self) -> impl Iterator<Item = (&str, Type)> {
        self.types.iter().map(|(name, &ty)| (name.as_str(), ty))
    }

    /// The type of `name`, if the schema has it.
    pub fn get(&self, name: &str) -> Option<Type> {
        self.types.get(name).copied()
    }

    /// Those of `attributes` the schema doesn't have yet, to
    /// [`add`](Self::add). Fails on the first one the schema has with
    /// another type. Reads only, so a space runs it under a read lock.
    pub fn additions<'a>(
        &self,
        attributes: &BTreeMap<&'a str, Type>,
    ) -> Result<Vec<(&'a str, Type)>, TypeError> {
        let mut new = Vec::new();
        for (&name, &ty) in attributes {
            if !self.knows(name, ty)? {
                new.push((name, ty));
            }
        }
        Ok(new)
    }

    /// Adds `new`, from [`additions`](Self::additions), or nothing if one of
    /// them conflicts. Checks them again: between a space's read lock for
    /// `additions` and its write lock for `add`, another `INSERT` may have
    /// added one, possibly with another type.
    pub fn add(&mut self, new: &[(&str, Type)]) -> Result<(), TypeError> {
        for &(name, ty) in new {
            self.knows(name, ty)?;
        }
        for &(name, ty) in new {
            if !self.types.contains_key(name) {
                self.types.insert(name.to_string(), ty);
            }
        }
        Ok(())
    }

    /// Whether the schema has `name`. Fails if it has it with a type other
    /// than `ty`.
    fn knows(&self, name: &str, ty: Type) -> Result<bool, TypeError> {
        match self.get(name) {
            None => Ok(false),
            Some(expected) if expected == ty => Ok(true),
            Some(expected) => Err(TypeError::Mismatch {
                attribute: name.to_string(),
                expected,
                actual: ty,
            }),
        }
    }
}

/// As `DESCRIBE` prints it, one attribute per line, by name:
///
/// ```text
/// {
///     fields={
///         age=(integer)
///         city=(string)
///     }
/// }
/// ```
impl fmt::Display for Schema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{{")?;
        writeln!(f, "    fields={{")?;
        for (name, ty) in self.iter() {
            writeln!(f, "        {name}=({ty})")?;
        }
        writeln!(f, "    }}")?;
        write!(f, "}}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mismatch(attribute: &str, expected: Type, actual: Type) -> TypeError {
        TypeError::Mismatch {
            attribute: attribute.to_string(),
            expected,
            actual,
        }
    }

    #[test]
    fn values_have_one_type_or_none() {
        assert_eq!(Type::of(&[]), Ok(None));
        let ints = [Value::Integer(1), Value::Integer(2)];
        assert_eq!(Type::of(&ints), Ok(Some(Type::Integer)));
        assert_eq!(Type::of(&[Value::from("x")]), Ok(Some(Type::String)));
    }

    #[test]
    fn values_of_two_types_differ() {
        let mixed = [Value::Integer(1), Value::Integer(2), Value::from("x")];
        let differing = Type::of(&mixed);
        assert_eq!(
            differing,
            Err(DifferingTypes {
                first: Type::Integer,
                other: Type::String,
            })
        );
        assert_eq!(
            differing.unwrap_err().to_string(),
            "values of types integer and string"
        );
    }

    #[test]
    fn additions_are_the_attributes_not_yet_known() {
        let mut schema = Schema::default();
        schema.add(&[("age", Type::Integer)]).unwrap();
        let attributes =
            BTreeMap::from([("age", Type::Integer), ("state", Type::String)]);
        let new = schema.additions(&attributes).unwrap();
        assert_eq!(new, [("state", Type::String)]);
        schema.add(&new).unwrap();
        assert_eq!(schema.get("state"), Some(Type::String));
    }

    #[test]
    fn an_attribute_of_the_schemas_other_type_conflicts() {
        let mut schema = Schema::default();
        schema.add(&[("age", Type::Integer)]).unwrap();
        let attributes = BTreeMap::from([("age", Type::String)]);
        let conflict = schema.additions(&attributes);
        assert_eq!(conflict, Err(mismatch("age", Type::Integer, Type::String)));
        assert_eq!(
            conflict.unwrap_err().to_string(),
            "attribute age is integer, not string"
        );
    }

    /// Another `INSERT` added `age` as a string between this one's
    /// `additions` and `add`: `add` rejects it and adds nothing.
    #[test]
    fn add_rechecks_what_was_added_meanwhile() {
        let mut schema = Schema::default();
        let attributes =
            BTreeMap::from([("age", Type::Integer), ("city", Type::String)]);
        let new = schema.additions(&attributes).unwrap();
        schema.add(&[("age", Type::String)]).unwrap();
        assert_eq!(
            schema.add(&new),
            Err(mismatch("age", Type::String, Type::Integer))
        );
        assert_eq!(schema.get("city"), None);
    }
}
