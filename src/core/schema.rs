//! Attribute types, and the schema a space checks values against.

use std::borrow::Borrow;
use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fmt;

use crate::core::value::Value;

#[derive(Debug, PartialEq, thiserror::Error)]
pub enum TypeError {
    /// `expected` is the type the schema has, `actual` the one given.
    #[error("attribute {attribute} is {expected}, not {actual}")]
    Mismatch {
        attribute: String,
        expected: Type,
        actual: Type,
    },
    #[error("expected {expected} values, got {actual}")]
    Arity { expected: usize, actual: usize },
    #[error("{value} is not a valid {target}")]
    Convert { value: String, target: Type },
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

impl Type {
    /// Parse raw text (CLI input, CSV cell, query literal) as this type.
    pub fn parse(self, raw: &str) -> Result<Value, TypeError> {
        Value::String(raw.to_owned()).convert(self)
    }
}

#[derive(Debug, Clone)]
pub struct Attribute {
    pub name: String,
    pub ty: Type,
}

impl PartialEq for Attribute {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}
impl Eq for Attribute {}

impl PartialOrd for Attribute {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Attribute {
    fn cmp(&self, other: &Self) -> Ordering {
        self.name.cmp(&other.name)
    }
}

/// Lets a set of attributes be looked up by name: `attributes.get("age")`.
/// Agrees with `Eq` and `Ord`, which compare names only.
impl Borrow<str> for Attribute {
    fn borrow(&self) -> &str {
        &self.name
    }
}

pub type AttributeSet = BTreeSet<Attribute>;

#[derive(Debug, Default)]
pub struct Schema {
    pub attributes: AttributeSet,
}

impl Schema {
    pub fn new(attrs: &[(&str, Type)]) -> Self {
        Schema {
            attributes: attrs
                .iter()
                .map(|&(n, ty)| Attribute {
                    name: n.to_owned(),
                    ty,
                })
                .collect(),
        }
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
            match self.attributes.get(a.name.as_str()) {
                Some(known) if known.ty != a.ty => {
                    return Err(TypeError::Mismatch {
                        attribute: a.name.clone(),
                        expected: known.ty,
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
        self.attributes.extend(new);
    }

    /// Check a row against the schema. No implicit conversion.
    pub fn check(&self, values: &[Value]) -> Result<(), TypeError> {
        if values.len() != self.attributes.len() {
            return Err(TypeError::Arity {
                expected: self.attributes.len(),
                actual: values.len(),
            });
        }
        for (attr, v) in self.attributes.iter().zip(values) {
            if v.ty() != attr.ty {
                return Err(TypeError::Mismatch {
                    attribute: attr.name.clone(),
                    expected: attr.ty,
                    actual: v.ty(),
                });
            }
        }
        Ok(())
    }

    /// Build a typed row from raw text fields.
    pub fn parse_values(&self, raw: &[&str]) -> Result<Vec<Value>, TypeError> {
        if raw.len() != self.attributes.len() {
            return Err(TypeError::Arity {
                expected: self.attributes.len(),
                actual: raw.len(),
            });
        }
        self.attributes
            .iter()
            .zip(raw)
            .map(|(a, r)| a.ty.parse(r))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attributes_are_found_by_name() {
        let schema =
            Schema::new(&[("state", Type::String), ("age", Type::Integer)]);
        let age = schema.attributes.get("age").unwrap();
        assert_eq!((age.name.as_str(), age.ty), ("age", Type::Integer));
        assert!(!schema.attributes.contains("city"));
    }

    fn attribute(name: &str, ty: Type) -> Attribute {
        Attribute {
            name: name.to_string(),
            ty,
        }
    }

    #[test]
    fn additions_are_the_attributes_not_yet_known() {
        let schema = Schema::new(&[("age", Type::Integer)]);
        let new = schema
            .additions(&[
                attribute("age", Type::Integer),
                attribute("state", Type::String),
            ])
            .unwrap();
        let names: Vec<_> = new.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["state"]);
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
