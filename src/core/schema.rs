//! Attribute types, and the schema a space checks expressions against.

use std::collections::BTreeMap;
use std::fmt;

use crate::core::term::Term;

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

    /// The attributes `terms` compare with values that the schema doesn't
    /// have yet, each with its type, to [`add`](Self::add) once the
    /// expression is stored. Fails on the first value whose type differs
    /// from the attribute's, as the schema has it or as an earlier value in
    /// `terms` gave it. An attribute compared only with `{}` gets no type.
    pub fn additions<'a>(
        &self,
        terms: impl IntoIterator<Item = &'a Term>,
    ) -> Result<Vec<(String, Type)>, TypeError> {
        let mut new: Vec<(String, Type)> = Vec::new();
        for term in terms {
            let mut known = self.get(&term.key).or_else(|| {
                new.iter().find(|(n, _)| *n == term.key).map(|&(_, t)| t)
            });
            for value in &term.values {
                let actual = value.ty();
                match known {
                    None => {
                        new.push((term.key.clone(), actual));
                        known = Some(actual);
                    }
                    Some(expected) if expected != actual => {
                        return Err(TypeError::Mismatch {
                            attribute: term.key.clone(),
                            expected,
                            actual,
                        });
                    }
                    Some(_) => {}
                }
            }
        }
        Ok(new)
    }

    /// Adds `new`, from [`additions`](Self::additions).
    pub fn add(&mut self, new: Vec<(String, Type)>) {
        self.types.extend(new);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::value::Value;

    fn int(key: &str) -> Term {
        Term::is_in(key, vec![Value::Integer(1)])
    }

    fn string(key: &str) -> Term {
        Term::is_in(key, vec![Value::from("x")])
    }

    fn mismatch(attribute: &str, expected: Type) -> TypeError {
        let actual = match expected {
            Type::Integer => Type::String,
            Type::String => Type::Integer,
        };
        TypeError::Mismatch {
            attribute: attribute.to_string(),
            expected,
            actual,
        }
    }

    #[test]
    fn additions_are_the_attributes_not_yet_known() {
        let mut schema = Schema::default();
        schema.add(vec![("age".to_string(), Type::Integer)]);
        let terms = [int("age"), string("state"), string("state")];
        let new = schema.additions(&terms).unwrap();
        assert_eq!(new, [("state".to_string(), Type::String)]);
        schema.add(new);
        assert_eq!(schema.get("state"), Some(Type::String));
    }

    #[test]
    fn an_attribute_compared_with_no_values_gets_no_type() {
        let empty = Term::is_in("a", vec![]);
        assert_eq!(Schema::default().additions([&empty]), Ok(vec![]));
    }

    #[test]
    fn a_value_of_the_schemas_other_type_conflicts() {
        let mut schema = Schema::default();
        schema.add(vec![("age".to_string(), Type::Integer)]);
        let conflict = schema.additions(&[string("age")]);
        assert_eq!(conflict, Err(mismatch("age", Type::Integer)));
        assert_eq!(
            conflict.unwrap_err().to_string(),
            "attribute age is integer, not string"
        );
    }

    #[test]
    fn values_of_both_types_in_one_expression_conflict() {
        let across = [string("a"), int("a")];
        let conflict = Schema::default().additions(&across);
        assert_eq!(conflict, Err(mismatch("a", Type::String)));
        let within =
            Term::is_in("a", vec![Value::Integer(1), Value::from("x")]);
        let conflict = Schema::default().additions([&within]);
        assert_eq!(conflict, Err(mismatch("a", Type::Integer)));
    }
}
