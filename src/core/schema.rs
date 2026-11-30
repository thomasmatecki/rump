//! Field types, and the schema a space checks expressions against.

use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use crate::core::value::{Value, ValueRef};

/// A field compared with values of a type other than the one it has:
/// `expected` is the type the field already has, `actual` the one given.
///
/// The message gives the field's scale if it's a decimal one, but not the
/// value's: `field age is integer, not decimal`.
#[derive(Debug, PartialEq, thiserror::Error)]
#[error("field {field} is {expected}, not {}", actual.kind())]
pub struct TypeMismatch {
    pub field: String,
    pub expected: Type,
    pub actual: Type,
}

/// The type of a field's values. A space's schema gives each field
/// exactly one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Type {
    String,
    Integer,
    Boolean,
    /// Fixed-point, stored in units of `10^-scale`: see
    /// [`decimal`](crate::core::decimal). A field's scale is the most places
    /// written for it in the `INSERT` that adds it, and never changes; a
    /// value's is its own places.
    Decimal {
        scale: u8,
    },
}

/// `integer`, `string`, `boolean` or `decimal(2)`, as `DESCRIBE` and error
/// messages name it.
impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::Decimal { scale } => write!(f, "decimal({scale})"),
            _ => f.write_str(self.kind()),
        }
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
        values
            .try_fold(first, |ty, other| {
                ty.join(other).ok_or(DifferingTypes { first: ty, other })
            })
            .map(Some)
    }

    /// The type of a field that values of `self` and `other` both give
    /// it: the same, a decimal for an integer and a decimal, as `10` is
    /// also `10.0`, and for two decimals the larger scale, so neither has
    /// a place it can't keep. `None` if they can't share a field.
    pub fn join(self, other: Type) -> Option<Type> {
        if self == other {
            return Some(self);
        }
        match (self, other) {
            (Type::Decimal { scale: a }, Type::Decimal { scale: b }) => {
                Some(Type::Decimal { scale: a.max(b) })
            }
            (Type::Integer, d @ Type::Decimal { .. })
            | (d @ Type::Decimal { .. }, Type::Integer) => Some(d),
            _ => None,
        }
    }

    /// Whether a field of this type takes a value of type `value`: its own,
    /// and on a decimal field an integer or a decimal of any places, which
    /// binding scales, failing on one with a nonzero digit past the field's
    /// scale. A decimal on an integer field isn't taken: write `10`, not
    /// `10.0`.
    pub fn accepts(self, value: Type) -> bool {
        match (self, value) {
            (Type::Decimal { .. }, Type::Decimal { .. } | Type::Integer) => {
                true
            }
            _ => self == value,
        }
    }

    /// Its name without a scale: `decimal` for any decimal.
    pub fn kind(self) -> &'static str {
        match self {
            Type::String => "string",
            Type::Integer => "integer",
            Type::Boolean => "boolean",
            Type::Decimal { .. } => "decimal",
        }
    }

    /// A decimal field's scale, `None` for any other type.
    pub fn scale(self) -> Option<u8> {
        match self {
            Type::Decimal { scale } => Some(scale),
            _ => None,
        }
    }
}

/// Values of two types where one was expected, e.g. `{1, 'x'}`. Names no
/// field: the caller knows which one the values belong to.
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

/// `#3`: how logs name a field when they only have its id.
impl fmt::Display for FieldId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.0)
    }
}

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
    /// field, as text and clients that don't cache ids do.
    pub const FIRST: FieldId = FieldId(0);
}

/// The type and id of each field a space has accepted. It only grows,
/// so an id keeps its meaning for as long as the schema lives.
#[derive(Debug, Default)]
pub struct Schema {
    /// Each field's id and type, by name.
    by_name: BTreeMap<Arc<str>, (FieldId, Type)>,
    /// Each field's name and type, at its id's index. The name is the
    /// same allocation as its key in `by_name`, so each is stored once.
    by_id: Vec<(Arc<str>, Type)>,
}

/// One field of a [`Described`] schema: its name, id and type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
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
    pub fields: Vec<Field>,
}

impl Schema {
    /// Each field and its type, by name.
    pub fn iter(&self) -> impl Iterator<Item = (&str, Type)> {
        self.by_name.iter().map(|(name, &(_, ty))| (&**name, ty))
    }

    /// A copy of each field from id `from` on, in id order: what a
    /// client that knows the ones before `from` is missing.
    pub fn since(&self, from: FieldId) -> Vec<Field> {
        let from = (from.0 as usize).min(self.by_id.len());
        (from..)
            .zip(&self.by_id[from..])
            .map(|(id, (name, ty))| Field {
                id: FieldId(id as u32),
                name: name.to_string(),
                ty: *ty,
            })
            .collect()
    }

    /// A copy of `name`'s field, if the schema has it.
    pub fn field(&self, name: &str) -> Option<Field> {
        self.by_name(name).map(|(id, ty)| Field {
            id,
            name: name.to_string(),
            ty,
        })
    }

    /// The name and type of the field with id `id`, if there is one:
    /// an index, no hashing.
    pub fn by_id(&self, id: FieldId) -> Option<(&str, Type)> {
        self.by_id
            .get(id.0 as usize)
            .map(|(name, ty)| (&**name, *ty))
    }

    /// The id and type of the field `name`, if the schema has it.
    pub fn by_name(&self, name: &str) -> Option<(FieldId, Type)> {
        self.by_name.get(name).copied()
    }

    /// The type of `name`, if the schema has it.
    pub fn get(&self, name: &str) -> Option<Type> {
        self.by_name(name).map(|(_, ty)| ty)
    }

    /// The id of `name`, if the schema has it.
    pub fn id(&self, name: &str) -> Option<FieldId> {
        self.by_name(name).map(|(id, _)| id)
    }

    /// Those of `fields` the schema doesn't have yet, to
    /// [`add`](Self::add). Fails on the first one the schema has with
    /// another type. Reads only, so a space runs it under a read lock.
    pub fn additions<'a>(
        &self,
        fields: &BTreeMap<&'a str, Type>,
    ) -> Result<Vec<(&'a str, Type)>, TypeMismatch> {
        let mut new = Vec::new();
        for (&name, &ty) in fields {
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
    #[tracing::instrument(
        level = "debug",
        skip_all,
        fields(fields = new.len()),
        err(level = "debug")
    )]
    pub fn add(&mut self, new: &[(&str, Type)]) -> Result<(), TypeMismatch> {
        for &(name, ty) in new {
            self.knows(name, ty)?;
        }
        for &(name, ty) in new {
            if !self.by_name.contains_key(name) {
                let id = self.by_name.len() as u32;
                assert!(id < FieldId::UNTYPED.0, "too many fields");
                let name: Arc<str> = Arc::from(name);
                self.by_name.insert(Arc::clone(&name), (FieldId(id), ty));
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
            Some(expected) if expected.accepts(ty) => Ok(true),
            Some(expected) => Err(TypeMismatch {
                field: name.to_string(),
                expected,
                actual: ty,
            }),
        }
    }
}

/// As `DESCRIBE` prints it, one field per line, by name:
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
        let mut by_name: Vec<_> = self.fields.iter().collect();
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

    fn mismatch(field: &str, expected: Type, actual: Type) -> TypeMismatch {
        TypeMismatch {
            field: field.to_string(),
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
    fn additions_are_the_fields_not_yet_known() {
        let mut schema = Schema::default();
        schema.add(&[("age", Type::Integer)]).unwrap();
        let fields =
            BTreeMap::from([("age", Type::Integer), ("state", Type::String)]);
        let new = schema.additions(&fields).unwrap();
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
    fn since_is_the_fields_from_an_id_on_in_id_order() {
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
    fn an_field_of_the_schemas_other_type_conflicts() {
        let mut schema = Schema::default();
        schema.add(&[("age", Type::Integer)]).unwrap();
        let fields = BTreeMap::from([("age", Type::String)]);
        let conflict = schema.additions(&fields);
        assert_eq!(conflict, Err(mismatch("age", Type::Integer, Type::String)));
        assert_eq!(
            conflict.unwrap_err().to_string(),
            "field age is integer, not string"
        );
    }

    /// Another `INSERT` added `age` as a string between this one's
    /// `additions` and `add`: `add` rejects it and adds nothing.
    #[test]
    fn add_rechecks_what_was_added_meanwhile() {
        let mut schema = Schema::default();
        let fields =
            BTreeMap::from([("age", Type::Integer), ("city", Type::String)]);
        let new = schema.additions(&fields).unwrap();
        schema.add(&[("age", Type::String)]).unwrap();
        assert_eq!(
            schema.add(&new),
            Err(mismatch("age", Type::String, Type::Integer))
        );
        assert_eq!(schema.get("city"), None);
    }
}
