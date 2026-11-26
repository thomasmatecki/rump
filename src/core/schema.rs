//! Attribute types, and the schema a space checks expressions against.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use crate::core::value::{Value, ValueRef};

/// An attribute compared with values of a type other than the one it has:
/// `expected` is the type the attribute already has, `actual` the one given.
#[derive(Debug, PartialEq, thiserror::Error)]
#[error("attribute {attribute} is {expected}, not {actual}")]
pub struct TypeMismatch {
    pub attribute: String,
    pub expected: Type,
    pub actual: Type,
}

/// The type of an attribute's values. A space's schema gives each attribute
/// exactly one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Type {
    String,
    Integer,
    Boolean,
}

/// `integer`, `string` or `boolean`, as error messages name it.
impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Type::String => "string",
            Type::Integer => "integer",
            Type::Boolean => "boolean",
        })
    }
}

impl Type {
    /// The one type all of `values` have, or `None` if there are none, as
    /// in `a IN {}`. Fails on the first value whose type differs from the
    /// first value's.
    pub fn of(values: &[Value]) -> Result<Option<Type>, DifferingTypes> {
        Type::of_ref(values.iter().map(Value::as_ref))
    }

    /// Like [`of`](Self::of), for borrowed values, such as an assignment's
    /// pointing into a command: copies none of them.
    pub fn of_ref<'a>(
        values: impl IntoIterator<Item = ValueRef<'a>>,
    ) -> Result<Option<Type>, DifferingTypes> {
        let mut values = values.into_iter().map(|v| v.ty());
        let Some(first) = values.next() else {
            return Ok(None);
        };
        match values.find(|&ty| ty != first) {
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

/// A field's number in its space's [`Schema`], which an engine indexes in
/// place of its name: smaller to store, and quicker to hash and compare.
/// Numbered from 0 in the order the schema added them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FieldId(u32);

impl FieldId {
    /// Field `n`, for code that indexes ids without a schema, such as tests
    /// and benchmarks. A space's ids come from its [`Schema`].
    pub const fn new(n: u32) -> Self {
        FieldId(n)
    }

    /// Its number, as the wire sends it.
    pub const fn get(self) -> u32 {
        self.0
    }

    /// For a name the schema doesn't have because nothing typed it: one
    /// compared only with `{}`. Normalization drops such terms (`k ∈ {}`
    /// can't hold, `k ∉ {}` always does), so this never reaches an index.
    pub const UNTYPED: FieldId = FieldId(u32::MAX);

    /// The first id a schema gives. A `DESCRIBE` from it asks for every
    /// attribute, as text and clients that don't cache ids do.
    pub const FIRST: FieldId = FieldId(0);
}

/// What a [`Schema`] holds for one attribute.
#[derive(Debug, Clone, Copy)]
pub struct Field {
    id: FieldId,
    ty: Type,
}

impl Field {
    pub fn id(&self) -> FieldId {
        self.id
    }
    pub fn ty(&self) -> &Type {
        &self.ty
    }
}

/// The type and id of each attribute a space has accepted. It only grows,
/// so an id keeps its meaning for as long as the schema lives.
#[derive(Debug, Default)]
pub struct Schema {
    /// Each attribute's id and type, by name.
    fields: BTreeMap<Arc<str>, Field>,
    /// Each attribute's name and type, at its id's index. The name is the
    /// same allocation as its key in `fields`, so each is stored once.
    by_id: Vec<(Arc<str>, Type)>,
}

/// One attribute of a [`Described`] schema: its name, id and type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    pub id: FieldId,
    pub name: String,
    pub ty: Type,
}

/// A copy of a space's schema, for `DESCRIBE`. Owned, so a reply holds no
/// lock on the schema and can outlive the space it came from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Described {
    /// The space's epoch: see [`Space::epoch`](crate::server::space::Space::epoch).
    pub epoch: u64,
    /// In id order, from the first id the `DESCRIBE` asked for.
    pub attributes: Vec<Attribute>,
}

impl Schema {
    /// Each attribute and its type, by name.
    pub fn iter(&self) -> impl Iterator<Item = (&str, Type)> {
        self.fields.iter().map(|(name, f)| (&**name, f.ty))
    }

    /// A copy of each attribute from id `from` on, in id order: what a
    /// client that knows the ones before `from` is missing.
    pub fn since(&self, from: FieldId) -> Vec<Attribute> {
        let from = (from.0 as usize).min(self.by_id.len());
        (from..)
            .zip(&self.by_id[from..])
            .map(|(id, (name, ty))| Attribute {
                id: FieldId(id as u32),
                name: name.to_string(),
                ty: *ty,
            })
            .collect()
    }

    /// A copy of `name`'s attribute, if the schema has it.
    pub fn attribute(&self, name: &str) -> Option<Attribute> {
        self.field(name).map(|f| Attribute {
            id: f.id,
            name: name.to_string(),
            ty: f.ty,
        })
    }

    /// The name and type of the attribute with id `id`, if there is one:
    /// an index, no hashing.
    pub fn by_id(&self, id: FieldId) -> Option<(&str, Type)> {
        self.by_id
            .get(id.0 as usize)
            .map(|(name, ty)| (&**name, *ty))
    }

    /// The id and type of `name`, if the schema has it.
    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.get(name)
    }

    /// The type of `name`, if the schema has it.
    pub fn get(&self, name: &str) -> Option<Type> {
        self.field(name).map(|f| f.ty)
    }

    /// The id of `name`, if the schema has it.
    pub fn id(&self, name: &str) -> Option<FieldId> {
        self.fields.get(name).map(|f| f.id)
    }

    /// Those of `attributes` the schema doesn't have yet, to
    /// [`add`](Self::add). Fails on the first one the schema has with
    /// another type. Reads only, so a space runs it under a read lock.
    pub fn additions<'a>(
        &self,
        attributes: &BTreeMap<&'a str, Type>,
    ) -> Result<Vec<(&'a str, Type)>, TypeMismatch> {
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
    pub fn add(&mut self, new: &[(&str, Type)]) -> Result<(), TypeMismatch> {
        for &(name, ty) in new {
            self.knows(name, ty)?;
        }
        for &(name, ty) in new {
            if !self.fields.contains_key(name) {
                let id = self.fields.len() as u32;
                assert!(id < FieldId::UNTYPED.0, "too many fields");
                let field = Field {
                    id: FieldId(id),
                    ty,
                };
                let name: Arc<str> = Arc::from(name);
                self.fields.insert(Arc::clone(&name), field);
                self.by_id.push((name, ty));
            }
        }
        Ok(())
    }

    /// Whether the schema has `name`. Fails if it has it with a type other
    /// than `ty`.
    fn knows(&self, name: &str, ty: Type) -> Result<bool, TypeMismatch> {
        match self.get(name) {
            None => Ok(false),
            Some(expected) if expected == ty => Ok(true),
            Some(expected) => Err(TypeMismatch {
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
impl fmt::Display for Described {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut by_name: Vec<_> = self.attributes.iter().collect();
        by_name.sort_by(|a, b| a.name.cmp(&b.name));
        writeln!(f, "{{")?;
        writeln!(f, "    fields={{")?;
        for a in by_name {
            writeln!(f, "        {}=({})", a.name, a.ty)?;
        }
        writeln!(f, "    }}")?;
        write!(f, "}}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mismatch(attribute: &str, expected: Type, actual: Type) -> TypeMismatch {
        TypeMismatch {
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
    fn borrowed_values_have_one_type_or_none() {
        assert_eq!(Type::of_ref([]), Ok(None));
        let ints = [ValueRef::Integer(1), ValueRef::Integer(2)];
        assert_eq!(Type::of_ref(ints), Ok(Some(Type::Integer)));
        assert_eq!(
            Type::of_ref([ValueRef::from("x"), ValueRef::Integer(1)]),
            Err(DifferingTypes {
                first: Type::String,
                other: Type::Integer,
            })
        );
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
    fn fields_are_numbered_in_the_order_added() {
        let mut schema = Schema::default();
        schema.add(&[("state", Type::String)]).unwrap();
        schema
            .add(&[("age", Type::Integer), ("state", Type::String)])
            .unwrap();
        assert_eq!(schema.id("state"), Some(FieldId(0)));
        assert_eq!(schema.id("age"), Some(FieldId(1)));
        assert_eq!(schema.id("city"), None);
    }

    /// What a client that knows the ids before `from` is missing.
    #[test]
    fn since_is_the_attributes_from_an_id_on_in_id_order() {
        let mut schema = Schema::default();
        schema.add(&[("state", Type::String)]).unwrap();
        schema.add(&[("age", Type::Integer)]).unwrap();
        let names = |from| -> Vec<_> {
            schema
                .since(FieldId(from))
                .into_iter()
                .map(|a| (a.id, a.name, a.ty))
                .collect()
        };
        assert_eq!(
            names(0),
            [
                (FieldId(0), "state".to_string(), Type::String),
                (FieldId(1), "age".to_string(), Type::Integer),
            ]
        );
        assert_eq!(names(1), [(FieldId(1), "age".to_string(), Type::Integer)]);
        assert_eq!(names(2), []);
        assert_eq!(names(9), []);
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
