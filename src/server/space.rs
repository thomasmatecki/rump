//! A [`Space`] is a named, separate index, like a postgres schema or a redis
//! database: what is inserted in one space doesn't match in another.

use std::hash::{BuildHasher, RandomState};
use std::sync::RwLock;
#[cfg(test)]
use std::sync::RwLockWriteGuard;

use tracing::debug;

use crate::core::assignment::KeyValue;
use crate::core::decimal::{ScaleError, integer_at_scale};
use crate::core::document::Document;
use crate::core::expr::ast::{BindError, BooleanExpr};
use crate::core::request::{FieldRef, Request};
use crate::core::schema::{
    Described, Field, FieldId, Schema, Type, TypeMismatch,
};
use crate::core::value::ValueRef;
use crate::server::engine::IdAssignment;

use super::engine::{DnfEngine, Engine, InvalidExpression, Response};
use super::{read_traced, write_traced};

/// A named space: its schema, and the engine `E` indexing its expressions.
///
/// The schema has a read-write lock; the engine does its own locking (see
/// [`Engine`]). A command never holds the schema's lock while it calls the
/// engine. An `INSERT` checks its expression against the schema, maps its
/// names to ids and checks the ids it was sent, then hands it to the
/// engine's [`insert`](Engine::insert); a `MATCH` does the same with its
/// assignment, then calls [`match_`](Engine::match_).
///
/// The schema gives each field one type. It starts empty and grows with
/// each `INSERT` whose expression names new fields, which it may not
/// compare with values of two types, or of a type other than the schema's.
/// A field stays in the schema even if the engine then rejects the
/// expression that added it.
pub struct Space<E: Engine = DnfEngine> {
    pub name: String,
    /// Picked at random when the space is created: see [`epoch`](Self::epoch).
    epoch: u64,
    schema: RwLock<Schema>,
    engine: E,
}

/// Why a command didn't run.
#[derive(Debug, thiserror::Error)]
pub enum ExecuteError {
    /// An `INSERT` or `MATCH` named a field with a type other than the space's.
    #[error(transparent)]
    Schema(#[from] TypeMismatch),
    /// A `MATCH` with a field the schema doesn't have.
    #[error("no field named {0}")]
    NoSuchField(String),
    /// The engine can't index the expression.
    #[error(transparent)]
    Engine(#[from] InvalidExpression),
    /// A `DESCRIBE` named a space that isn't open.
    #[error("no space named {0}")]
    NoSuchSpace(String),
    /// A `MATCH` or `INSERT` used ids from another epoch of the space.
    #[error("field ids are from another epoch of the space")]
    StaleSchema,
    /// A `MATCH` or `INSERT` used an id past the end of the schema.
    #[error("no field with id {}", .0.get())]
    UnknownField(FieldId),
    /// A value too large for the decimal field it was given to, in units of
    /// its scale.
    #[error("{value} is too large for decimal field {field}")]
    TooLargeForDecimal { field: String, value: String },
    /// A decimal with a nonzero digit past the scale of the field it was
    /// given to, which no value of the field can equal.
    #[error("{value} has more places than decimal field {field}'s {scale}")]
    TooPrecise {
        field: String,
        value: String,
        scale: u8,
    },
}

impl<E: Engine> Space<E> {
    /// An empty space, indexed by `engine`.
    pub fn new(name: impl Into<String>, engine: E) -> Self {
        let name = name.into();
        Space {
            // `RandomState`'s keys are random per process and differ for
            // each one made, so spaces of one name differ across restarts.
            epoch: RandomState::new().hash_one(&name),
            name,
            schema: RwLock::default(),
            engine,
        }
    }

    /// Tells this space from an earlier or later one of the same name. The
    /// schema only grows, so a field's id keeps its meaning while the
    /// space lives; a client that caches ids checks they're from this epoch.
    pub fn epoch(&self) -> u64 {
        self.epoch
    }

    /// Runs `request`. A `MATCH`'s documents borrow from the engine, for as
    /// long as the space lives; no lock is held once this returns. A panic
    /// while another session held a lock doesn't poison it for the rest.
    #[tracing::instrument(
        name = "space",
        level = "debug",
        skip_all,
        fields(space = %self.name, engine = E::NAME),
        err(level = "debug"),
    )]
    pub fn execute(
        &self,
        request: Request,
    ) -> Result<Response<'_>, ExecuteError> {
        match request {
            Request::Insert {
                expr,
                document,
                epoch,
            } => {
                let (expr, added) = self.reconcile(expr, epoch)?;
                self.insert(expr, document)?;
                Ok(Response::Inserted { added })
            }
            Request::Match { assignment, epoch } => {
                let assignment = self.bind(&assignment, epoch)?;
                Ok(Response::Documents(self.match_(&assignment)))
            }
            // A session sends `DESCRIBE <name>` to the space it names.
            Request::Describe { from, .. } => {
                Ok(Response::Schema(self.describe(from)))
            }
        }
    }

    /// `INSERT`: stores `document` under `expr`. Fails, storing nothing, if
    /// the engine can't index `expr`.
    #[tracing::instrument(level = "debug", skip_all, err(level = "debug"))]
    pub fn insert(
        &self,
        expr: BooleanExpr<FieldId>,
        document: Document,
    ) -> Result<(), InvalidExpression> {
        self.engine.insert(expr, document)
    }

    /// `MATCH`: the documents whose expressions `assignment` satisfies.
    #[tracing::instrument(
        name = "match",
        level = "trace",
        skip(self, assignment)
    )]
    pub fn match_(&self, assignment: &IdAssignment<'_>) -> Vec<&Document> {
        self.engine.match_(assignment)
    }

    /// A copy of the space's schema from field `from` on, taken under its
    /// read lock.
    #[tracing::instrument(
        level = "trace",
        skip_all,
        fields(space = %self.name, from = %from)
    )]
    pub fn describe(&self, from: FieldId) -> Described {
        Described {
            epoch: self.epoch,
            fields: read_traced(&self.schema, "schema").since(from),
        }
    }

    /// Holds the schema's write lock, so commands on the space wait for the
    /// guard to drop. For tests of what waiting does to other spaces.
    #[cfg(test)]
    pub(crate) fn lock_schema(&self) -> RwLockWriteGuard<'_, Schema> {
        super::write(&self.schema)
    }

    /// `expr` keyed by id: each field name replaced by its id, after
    /// checking it against the schema and adding the fields the schema
    /// doesn't have yet, which it returns with their ids. Each id is checked
    /// as [`bind`](Self::bind) checks a `MATCH`'s, against `epoch` and the
    /// schema's type for it.
    ///
    /// Takes the schema's write lock only if there are new fields. The
    /// `INSERT` counterpart of [`bind`](Self::bind).
    #[tracing::instrument(level = "debug", skip_all, err(level = "debug"))]
    fn reconcile(
        &self,
        expr: BooleanExpr<FieldRef<String>>,
        epoch: Option<u64>,
    ) -> Result<(BooleanExpr<FieldId>, Vec<Field>), ExecuteError> {
        let fields = expr.fields()?;
        let read_schema = read_traced(&self.schema, "schema");
        self.check_ids(&expr, epoch, &read_schema)?;
        let new = read_schema.additions(&fields)?;
        if new.is_empty() {
            return Ok((expr.bind(&read_schema)?, Vec::new()));
        }
        debug!(fields = ?new, "adding new fields");
        drop(read_schema);
        let mut write_schema = write_traced(&self.schema, "schema");
        // Checks '&new' again; in case concurrent insert added more between the
        // read lock for additions` and write lock.
        write_schema.add(&new)?;
        // Another `INSERT` may have added some of them first: they're still
        // new to whoever sent this one.
        let added = new
            .iter()
            .filter_map(|&(name, _)| write_schema.field(name))
            .collect();
        Ok((expr.bind(&write_schema)?, added))
    }

    /// Checks `expr`'s terms by id: that `epoch` is this space's, that
    /// `schema` has each id, and that each term's values have its type. A
    /// field by id is already in the schema, whose types never change, so
    /// this needn't hold the lock once it returns.
    #[tracing::instrument(level = "trace", skip_all, err(level = "trace"))]
    fn check_ids(
        &self,
        expr: &BooleanExpr<FieldRef<String>>,
        epoch: Option<u64>,
        schema: &Schema,
    ) -> Result<(), ExecuteError> {
        for term in expr.terms() {
            let FieldRef::Id(id) = term.key else {
                continue;
            };
            if epoch != Some(self.epoch) {
                return Err(ExecuteError::StaleSchema);
            }
            let (name, expected) =
                schema.by_id(id).ok_or(ExecuteError::UnknownField(id))?;
            let mismatch = |expected, actual| TypeMismatch {
                field: name.to_string(),
                expected,
                actual,
            };
            match term.ty().map_err(|d| mismatch(d.first, d.other))? {
                Some(actual) if !expected.accepts(actual) => {
                    return Err(mismatch(expected, actual).into());
                }
                Some(_) | None => {}
            }
        }
        Ok(())
    }

    /// `assignment` keyed by id: each name replaced by its id, leaving out
    /// the names the schema doesn't have, since no stored expression tests
    /// them, and each id checked against the schema. Fails on the first
    /// value of a type other than its field's, on an id the schema doesn't
    /// have, or on any id if `epoch` isn't this space's.
    #[tracing::instrument(
        level = "trace",
        skip_all,
        fields(pairs = assignment.len(), bound = tracing::field::Empty),
        err(level = "trace")
    )]
    fn bind<'a>(
        &self,
        assignment: &[KeyValue<'a, FieldRef<&str>>],
        epoch: Option<u64>,
    ) -> Result<Vec<KeyValue<'a, FieldId>>, ExecuteError> {
        let schema = read_traced(&self.schema, "schema");
        let mut bound = Vec::with_capacity(assignment.len());
        for kv in assignment {
            let (name, id, ty) = match kv.key {
                FieldRef::Name(name) => {
                    // TODO(#54): strict mode: fail with
                    // `ExecuteError::NoSuchField` rather than leave it out.
                    let Some((id, ty)) = schema.by_name(name) else {
                        continue;
                    };
                    (name, id, ty)
                }
                FieldRef::Id(id) => {
                    if epoch != Some(self.epoch) {
                        return Err(ExecuteError::StaleSchema);
                    }
                    let (name, ty) = schema
                        .by_id(id)
                        .ok_or(ExecuteError::UnknownField(id))?;
                    (name, id, ty)
                }
            };
            bound.push(typed(name, id, ty, kv)?);
        }
        // Fewer than `pairs` if the schema lacks some names.
        tracing::Span::current().record("bound", bound.len());
        Ok(bound)
    }
}

/// `kv` keyed by `id`, the id of the field `name` of type `expected`,
/// or a mismatch if its value has another type.
fn typed<'a, K>(
    name: &str,
    id: FieldId,
    expected: Type,
    kv: &KeyValue<'a, K>,
) -> Result<KeyValue<'a, FieldId>, ExecuteError> {
    let actual = kv.value.ty();
    if !expected.accepts(actual) {
        debug!(
            field = %name,
            expected = ?expected,
            actual = ?actual,
            "type mismatch"
        );
        return Err(TypeMismatch {
            field: name.to_string(),
            expected,
            actual,
        }
        .into());
    }
    // A decimal field's values are units of its scale, as its terms are.
    let Some(scale) = expected.scale() else {
        return Ok(KeyValue {
            key: id,
            value: kv.value,
        });
    };
    let units = match kv.value {
        ValueRef::Decimal(d) => d.at_scale(scale),
        ValueRef::Integer(i) => {
            integer_at_scale(i, scale).ok_or(ScaleError::TooLarge)
        }
        value => {
            return Ok(KeyValue { key: id, value });
        }
    };
    let units = units.map_err(|error| {
        unscalable(name.to_string(), scale, kv.value.to_string(), error)
    })?;
    Ok(KeyValue {
        key: id,
        value: ValueRef::Integer(units),
    })
}

/// The error for `value` on the decimal field `field` of scale `scale`.
fn unscalable(
    field: String,
    scale: u8,
    value: String,
    error: ScaleError,
) -> ExecuteError {
    match error {
        ScaleError::TooLarge => {
            ExecuteError::TooLargeForDecimal { field, value }
        }
        ScaleError::TooPrecise => ExecuteError::TooPrecise {
            field,
            value,
            scale,
        },
    }
}

impl From<Box<BindError>> for ExecuteError {
    fn from(e: Box<BindError>) -> Self {
        let e = *e;
        unscalable(e.field, e.scale, e.value.to_string(), e.error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::commands::grammar::CommandParser;
    use crate::server::engine::DnfEngine;

    /// Runs `text` in `space` and prints the result, as the console would.
    fn run(space: &Space, text: &str) -> String {
        let command = CommandParser::new().parse_str(text).unwrap();
        match space.execute(command.into()) {
            Ok(response) => response.to_string(),
            Err(error) => format!("error: {error}"),
        }
    }

    /// A `MATCH` of `by_id`, with the ids from epoch `epoch`.
    fn match_by_id(
        space: &Space,
        by_id: Vec<KeyValue<'_, FieldId>>,
        epoch: u64,
    ) -> String {
        let request = Request::Match {
            assignment: by_id
                .into_iter()
                .map(|kv| KeyValue::new(FieldRef::Id(kv.key), kv.value))
                .collect(),
            epoch: Some(epoch),
        };
        match space.execute(request) {
            Ok(response) => response.to_string(),
            Err(error) => format!("error: {error}"),
        }
    }

    /// By id, as by name: `a` is field 0, `b` field 1.
    #[test]
    fn a_match_by_id_finds_what_one_by_name_does() {
        let space = Space::new("s", DnfEngine::new());
        run(&space, "INSERT a = 1 AND b = 'x' MATCHING {id=1}");
        let both = vec![
            KeyValue::new(FieldId::new(0), 1),
            KeyValue::new(FieldId::new(1), "x"),
        ];
        assert_eq!(
            match_by_id(&space, both, space.epoch()),
            run(&space, "MATCH {a=1, b='x'}")
        );
        assert_eq!(
            match_by_id(
                &space,
                vec![KeyValue::new(FieldId::new(0), 1)],
                space.epoch()
            ),
            "<<[\n]"
        );
    }

    /// Ids from another epoch, an id past the schema, and a value of the
    /// wrong type are refused.
    #[test]
    fn a_match_by_id_checks_the_ids() {
        let space = Space::new("s", DnfEngine::new());
        run(&space, "INSERT a = 1 MATCHING {id=1}");
        let a = |v| vec![KeyValue::new(FieldId::new(0), v)];
        assert_eq!(
            match_by_id(&space, a(1), space.epoch().wrapping_add(1)),
            "error: field ids are from another epoch of the space"
        );
        assert_eq!(
            match_by_id(
                &space,
                vec![KeyValue::new(FieldId::new(1), 1)],
                space.epoch()
            ),
            "error: no field with id 1"
        );
        let wrong = vec![KeyValue::new(FieldId::new(0), "x")];
        assert_eq!(
            match_by_id(&space, wrong, space.epoch()),
            "error: field a is integer, not string"
        );
    }

    /// `text`'s `INSERT` with the terms on `known` by id, their ids their
    /// indexes there, from epoch `epoch`.
    fn insert_by_id(
        space: &Space,
        text: &str,
        known: &[&str],
        epoch: u64,
    ) -> String {
        let command = CommandParser::new().parse_str(text).unwrap();
        let Request::Insert { expr, document, .. } = command.into() else {
            panic!("not an insert: {text}");
        };
        let expr = expr.map_keys(|key| match key {
            FieldRef::Name(name) => match known.iter().position(|&k| k == name)
            {
                Some(id) => FieldRef::Id(FieldId::new(id as u32)),
                None => FieldRef::Name(name),
            },
            key => key,
        });
        let request = Request::Insert {
            expr,
            document,
            epoch: Some(epoch),
        };
        match space.execute(request) {
            Ok(response) => response.to_string(),
            Err(error) => format!("error: {error}"),
        }
    }

    /// An `INSERT` by id stores what one by name does: a `MATCH` by name
    /// finds it. Terms by name beside them still add their fields.
    #[test]
    fn an_insert_by_id_matches_by_name() {
        let space = Space::new("s", DnfEngine::new());
        run(&space, "INSERT a = 1 AND b = 'x' MATCHING {id=1}");
        let text = "INSERT a = 2 AND (b = 'y' OR NOT c = TRUE) MATCHING {id=2}";
        assert_eq!(
            insert_by_id(&space, text, &["a", "b"], space.epoch()),
            "<<inserted"
        );
        assert_eq!(run(&space, "MATCH {a=2, b='y'}"), "<<[\n    {id=2}\n]");
        assert_eq!(run(&space, "MATCH {a=2, c=FALSE}"), "<<[\n    {id=2}\n]");
        assert_eq!(run(&space, "MATCH {a=1, b='x'}"), "<<[\n    {id=1}\n]");
    }

    /// Ids from another epoch, an id past the schema, and a value of the
    /// wrong type are refused, as for a `MATCH`, and nothing is stored.
    #[test]
    fn an_insert_by_id_checks_the_ids() {
        let space = Space::new("s", DnfEngine::new());
        run(&space, "INSERT a = 1 MATCHING {id=1}");
        let insert =
            |text, epoch| insert_by_id(&space, text, &["a", "b"], epoch);
        let epoch = space.epoch();
        assert_eq!(
            insert("INSERT a = 2 MATCHING {id=2}", epoch.wrapping_add(1)),
            "error: field ids are from another epoch of the space"
        );
        assert_eq!(
            insert("INSERT b = 2 MATCHING {id=2}", epoch),
            "error: no field with id 1"
        );
        assert_eq!(
            insert("INSERT a = 'x' MATCHING {id=2}", epoch),
            "error: field a is integer, not string"
        );
        assert_eq!(run(&space, "MATCH {a=2}"), "<<[\n]");
        assert_eq!(
            run(&space, "DESCRIBE"),
            "<<{\n    fields={\n        a=(integer)\n    }\n}"
        );
    }

    /// Spaces differ by epoch even with one name, as a space recreated after
    /// a restart does.
    #[test]
    fn spaces_have_their_own_epochs() {
        let a = Space::new("a", DnfEngine::new());
        let b = Space::new("a", DnfEngine::new());
        assert_ne!(a.epoch(), b.epoch());
    }

    /// `DESCRIBE` prints by name, though the schema keeps ids in the order
    /// they were added.
    #[test]
    fn describe_prints_by_name() {
        let space = Space::new("s", DnfEngine::new());
        run(&space, "INSERT zone = 1 MATCHING {}");
        run(&space, "INSERT area = 'x' MATCHING {}");
        assert_eq!(
            run(&space, "DESCRIBE"),
            "<<{\n    fields={\n        area=(string)\n        zone=(integer)\n    }\n}"
        );
    }

    /// From `from` on, in id order: the fields a client is missing.
    #[test]
    fn describe_from_an_id_gives_the_later_fields() {
        let space = Space::new("s", DnfEngine::new());
        run(&space, "INSERT zone = 1 MATCHING {}");
        run(&space, "INSERT area = 'x' AND code = 2 MATCHING {}");
        let names = |from| -> Vec<_> {
            space
                .describe(FieldId::new(from))
                .fields
                .into_iter()
                .map(|a| a.name)
                .collect()
        };
        assert_eq!(names(0), ["zone", "area", "code"]);
        assert_eq!(names(1), ["area", "code"]);
        assert_eq!(names(3), Vec::<String>::new());
    }

    /// Each space has its own index and schema: an `INSERT` in one neither
    /// matches in the other nor types its fields there.
    #[test]
    fn spaces_are_separate() {
        let a = Space::new("a", DnfEngine::new());
        let b = Space::new("b", DnfEngine::new());
        run(&a, "INSERT age=1 MATCHING {id=1}");
        assert_eq!(run(&b, "MATCH {age=1}"), "<<[\n]");
        assert_eq!(run(&b, "INSERT age='x' MATCHING {id=2}"), "<<inserted");
    }

    /// The engine sees field ids: matches find documents by the ids of the
    /// fields named, whichever order the schema added them in.
    #[test]
    fn matches_by_field_id() {
        let space = Space::new("s", DnfEngine::new());
        run(&space, "INSERT b=2 MATCHING {id=1}");
        run(&space, "INSERT a=1 AND b=2 MATCHING {id=2}");
        assert_eq!(
            run(&space, "MATCH {a=1 b=2}"),
            "<<[\n    {id=1}\n    {id=2}\n]"
        );
        assert_eq!(run(&space, "MATCH {b=2}"), "<<[\n    {id=1}\n]");
        assert_eq!(
            run(&space, "MATCH {b=2 unknown=3}"),
            "<<[\n    {id=1}\n]",
            "a field the schema doesn't have is left out"
        );
        assert_eq!(
            run(&space, "MATCH {b='x'}"),
            "error: field b is integer, not string",
        );
    }

    /// A field compared only with `{}` gets no type, so no id, and its
    /// terms normalize away: `NOT tag IN {}` always holds.
    #[test]
    fn untyped_fields_insert_and_match() {
        let space = Space::new("s", DnfEngine::new());
        let inserted =
            run(&space, "INSERT a=1 AND NOT tag IN {} MATCHING {id=1}");
        assert_eq!(inserted, "<<inserted");
        assert_eq!(run(&space, "MATCH {a=1}"), "<<[\n    {id=1}\n]");
        assert_eq!(
            run(&space, "DESCRIBE"),
            "<<{\n    fields={\n        a=(integer)\n    }\n}"
        );
    }

    /// The index keys `TRUE` as `1`. That's safe only because a field has
    /// one type, so a boolean never meets an integer: matching a boolean
    /// field with `1`, or an integer field with `TRUE`, is a type
    /// error, not a match.
    #[test]
    fn booleans_never_meet_integers() {
        let space = Space::new("s", DnfEngine::new());
        run(&space, "INSERT done MATCHING {id=1}");
        run(&space, "INSERT n = 1 MATCHING {id=2}");
        assert_eq!(run(&space, "MATCH {done=TRUE}"), "<<[\n    {id=1}\n]");
        assert_eq!(run(&space, "MATCH {n=1}"), "<<[\n    {id=2}\n]");
        assert_eq!(
            run(&space, "MATCH {done=1}"),
            "error: field done is boolean, not integer",
        );
        assert_eq!(
            run(&space, "MATCH {n=TRUE}"),
            "error: field n is integer, not boolean",
        );
        assert_eq!(
            run(&space, "INSERT done = 1 MATCHING {id=3}"),
            "error: field done is boolean, not integer",
        );
    }

    /// `units` of `10^-places` as a decimal literal: `-1250` at 2 places
    /// is `-12.50`.
    fn written(units: i64, places: u32) -> String {
        let (sign, abs) =
            (if units < 0 { "-" } else { "" }, units.unsigned_abs());
        let unit = 10_u64.pow(places);
        format!(
            "{sign}{}.{:0width$}",
            abs / unit,
            abs % unit,
            width = places as usize
        )
    }

    /// A number as written, and its value in millionths: an integer, or a
    /// decimal of 1 to 6 places, so past the field's scale about half the
    /// time, and a bound then rounds.
    fn literal() -> impl proptest::strategy::Strategy<Value = (String, i128)> {
        use proptest::prelude::*;
        prop_oneof![
            (-20_i64..=20)
                .prop_map(|i| (i.to_string(), i128::from(i) * 1_000_000)),
            (-20_000_000_i64..=20_000_000, 1_u32..=6).prop_map(
                |(n, places)| {
                    // `n` millionths at `places` places, toward zero to fit.
                    let unit = 10_i64.pow(6 - places);
                    let units = n / unit;
                    (written(units, places), i128::from(units * unit))
                }
            ),
        ]
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig::with_cases(2_000))]

        /// On a decimal field of any scale from 1 to 4, a comparison with
        /// an integer or a decimal bound, of up to 6 places, matches
        /// exactly the values it holds for as numbers, and so does
        /// `BETWEEN`: bounds scale and round to the field's scale the way
        /// that keeps their meaning.
        #[test]
        fn decimal_comparisons_agree_with_arithmetic(
            scale in 1_u32..=4,
            op in proptest::sample::select(vec!["<", "<=", ">", ">=", "BETWEEN"]),
            a in literal(),
            b in literal(),
            uniform in -20_000_000_i64..=20_000_000,
            near in proptest::bool::weighted(0.8),
            near_hi in proptest::bool::ANY,
            offset in proptest::prop_oneof![-3_i64..=3, -15_000_i64..=15_000],
        ) {
            // `BETWEEN` low end first, so it's seldom empty.
            let ((lo, lo_value), (hi, hi_value)) =
                if op == "BETWEEN" && a.1 > b.1 { (b, a) } else { (a, b) };
            // In units of the field's scale: mostly a few units from a
            // bound, where scaling and rounding decide the answer.
            let per_unit = 10_i64.pow(6 - scale);
            let bound = if near_hi && op == "BETWEEN" { hi_value } else { lo_value };
            let units = if near {
                (bound as i64).div_euclid(per_unit) + offset
            } else {
                uniform / per_unit
            };
            let space = Space::new("s", DnfEngine::new());
            // The first value sets the field's scale.
            let first = written(-999 * 10_i64.pow(scale), scale);
            run(&space, &format!("INSERT price = {first} MATCHING {{id=0}}"));
            let clause = match op {
                "BETWEEN" => format!("price BETWEEN {lo} AND {hi}"),
                op => format!("price {op} {lo}"),
            };
            let inserted = run(&space, &format!("INSERT {clause} MATCHING {{id=1}}"));
            proptest::prop_assert_eq!(&inserted, "<<inserted", "{}", clause);
            let value = written(units, scale);
            let found = run(&space, &format!("MATCH {{price={value}}}"));
            let v = i128::from(units) * i128::from(per_unit);
            let holds = match op {
                "<" => v < lo_value,
                "<=" => v <= lo_value,
                ">" => v > lo_value,
                ">=" => v >= lo_value,
                _ => lo_value <= v && v <= hi_value,
            };
            proptest::prop_assert_eq!(found.contains("id=1"), holds, "{} with {} at scale {}", clause, value, scale);
        }
    }
}
