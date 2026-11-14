//! Attribute types, and the schema a space checks expressions against.

use std::collections::BTreeMap;
use std::fmt;

/// An attribute given values of a type other than the one it has.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum TypeError {
    /// `expected` is the type the schema has, `actual` the one given.
    #[error("attribute {attribute} is {expected}, not {actual}")]
    Mismatch {
        attribute: String,
        expected: Type,
        actual: Type,
    },
}

/// The type of an attribute's values. In an expression each attribute has
/// exactly one: the parser rejects an attribute compared with no values, or
/// with values of both types.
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

/// An attribute's name and type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    pub name: String,
    pub ty: Type,
}

/// The type of each attribute a space has seen.
#[derive(Debug, Default)]
pub struct Schema {
    types: BTreeMap<String, Type>,
}

impl Schema {
    /// The type of `name`, if the schema has it.
    pub fn get(&self, name: &str) -> Option<Type> {
        self.types.get(name).copied()
    }

    /// Those of `attributes` the schema doesn't have yet, to
    /// [`add`](Self::add) once whatever they describe is stored. Fails on
    /// the first one the schema has with another type.
    pub fn additions(
        &self,
        attributes: &[Attribute],
    ) -> Result<Vec<Attribute>, TypeError> {
        let mut new = Vec::new();
        for a in attributes {
            match self.get(&a.name) {
                Some(known) if known != a.ty => {
                    return Err(TypeError::Mismatch {
                        attribute: a.name.clone(),
                        expected: known,
                        actual: a.ty,
                    });
                }
                Some(_) => {}
                None => new.push(a.clone()),
            }
        }
        Ok(new)
    }

    /// Adds `new`, from [`additions`](Self::additions).
    pub fn add(&mut self, new: Vec<Attribute>) {
        self.types.extend(new.into_iter().map(|a| (a.name, a.ty)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attribute(name: &str, ty: Type) -> Attribute {
        Attribute {
            name: name.to_string(),
            ty,
        }
    }

    #[test]
    fn additions_are_the_attributes_not_yet_known() {
        let mut schema = Schema::default();
        schema.add(vec![attribute("age", Type::Integer)]);
        let new = schema
            .additions(&[
                attribute("age", Type::Integer),
                attribute("state", Type::String),
            ])
            .unwrap();
        assert_eq!(new, [attribute("state", Type::String)]);
        schema.add(new);
        assert_eq!(schema.get("state"), Some(Type::String));
        assert_eq!(schema.get("city"), None);
    }

    #[test]
    fn an_attribute_of_another_type_conflicts() {
        let mut schema = Schema::default();
        schema.add(vec![attribute("age", Type::Integer)]);
        let conflict = schema.additions(&[attribute("age", Type::String)]);
        assert_eq!(
            conflict,
            Err(TypeError::Mismatch {
                attribute: "age".to_string(),
                expected: Type::Integer,
                actual: Type::String,
            })
        );
        assert_eq!(
            conflict.unwrap_err().to_string(),
            "attribute age is integer, not string"
        );
    }
}
