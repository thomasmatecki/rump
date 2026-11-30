//! Test fixtures shared by the index's modules: field ids, terms and
//! pairs to build conjunctions and assignments from, and the index in
//! [`ConjunctionIndex`]'s doc comment.

use super::ConjunctionIndex;
use crate::core::assignment::KeyValue;
use crate::core::schema::FieldId;
use crate::core::term::{Conjunction, Term};
use crate::core::value::{Value, ValueRef};

// Fields by id, as a space's engine keys its index. Numbered in name
// order, so posting keys sort as the doc comment's table lists them.
pub(super) const AGE: FieldId = FieldId::new(0);
pub(super) const GENDER: FieldId = FieldId::new(1);
pub(super) const STATE: FieldId = FieldId::new(2);
pub(super) const TAG: FieldId = FieldId::new(3);
pub(super) const COLOR: FieldId = FieldId::new(4);
pub(super) const INCOME: FieldId = FieldId::new(5);
pub(super) const ZIP: FieldId = FieldId::new(6);
pub(super) const A: FieldId = FieldId::new(7);
pub(super) const B: FieldId = FieldId::new(8);

/// A `MATCH` pair.
pub(super) fn kv<'a>(
    key: FieldId,
    value: impl Into<ValueRef<'a>>,
) -> KeyValue<'a, FieldId> {
    KeyValue::new(key, value)
}

/// `key ∈ values`
pub(super) fn is_in(key: FieldId, values: Vec<Value>) -> Term<FieldId> {
    term(key, false, values)
}

/// `key ∉ values`
pub(super) fn not_in(key: FieldId, values: Vec<Value>) -> Term<FieldId> {
    term(key, true, values)
}

pub(super) fn term(
    key: FieldId,
    negated: bool,
    values: Vec<Value>,
) -> Term<FieldId> {
    Term {
        key,
        negated,
        values,
        ranges: Vec::new(),
    }
}

/// The simplified conjunction of `terms`, which must be satisfiable.
pub(super) fn conj(terms: Vec<Term<FieldId>>) -> Conjunction<FieldId> {
    Conjunction::simplify(&terms).expect("satisfiable")
}

/// `key ∈ [lo, hi]`.
pub(super) fn range(key: FieldId, lo: i64, hi: i64) -> Term<FieldId> {
    let mut term = is_in(key, vec![]);
    term.ranges
        .push(crate::core::term::Interval::new(lo, hi).unwrap());
    term
}

/// The example in [`ConjunctionIndex`]'s doc comment, c0 to c5,
/// inserted in order.
pub(super) fn doc_example() -> ConjunctionIndex<FieldId> {
    let i = Value::Integer;
    let s = |v: &str| Value::from(v);
    let mut index = ConjunctionIndex::new();
    for terms in [
        vec![is_in(AGE, vec![i(3)])],
        vec![is_in(AGE, vec![i(3)]), is_in(STATE, vec![s("NY")])],
        vec![
            is_in(AGE, vec![i(3)]),
            is_in(GENDER, vec![s("M")]),
            not_in(STATE, vec![s("CA")]),
        ],
        vec![is_in(AGE, vec![i(3), i(4)])],
        vec![not_in(STATE, vec![s("CA"), s("NY")])],
        vec![
            is_in(TAG, vec![s("a"), s("b")]),
            is_in(TAG, vec![s("b"), s("c")]),
        ],
    ] {
        index.insert(conj(terms));
    }
    index
}
