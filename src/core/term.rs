//! Predicates shared by the expression pipeline (which produces them) and
//! the index (which stores them).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::core::assignment::Value;

/// A membership predicate on a single key: `key ∈ values`, or `key ∉ values`
/// when `negated` is set.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Term {
    pub key: String,
    pub negated: bool,
    pub values: Vec<Value>,
}

impl Term {
    /// Takes the key by value, so a caller that owns a `String` (the
    /// grammar does) moves it in rather than copying it.
    pub fn new(
        key: impl Into<String>,
        negated: bool,
        values: Vec<Value>,
    ) -> Self {
        Self {
            key: key.into(),
            negated,
            values,
        }
    }

    /// `key ∈ values`
    pub fn is_in(key: impl Into<String>, values: Vec<Value>) -> Self {
        Self::new(key, false, values)
    }

    /// `key ∉ values`
    pub fn not_in(key: impl Into<String>, values: Vec<Value>) -> Self {
        Self::new(key, true, values)
    }

    /// Flips `∈`/`∉`. This is how normalization pushes `NOT` into the leaves, so
    /// `BooleanExpr` never needs a negated leaf of its own.
    /// Takes `self`: normalization owns the term, so it flips it in place.
    pub fn negate(self) -> Self {
        Self {
            negated: !self.negated,
            ..self
        }
    }
}

/// e.g. `age ∉ {3, 4}`.
impl fmt::Display for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let op = if self.negated { "∉" } else { "∈" };
        let values: Vec<String> =
            self.values.iter().map(ToString::to_string).collect();
        write!(f, "{} {op} {{{}}}", self.key, values.join(", "))
    }
}

/// One disjunct of a DNF, and the unit the index stores and returns.
///
/// Always in [simplified](Self::simplify) form, which is its only
/// constructor, so the index can post one as is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Conjunction {
    terms: Vec<Term>,
}

impl Conjunction {
    pub fn terms(&self) -> &[Term] {
        &self.terms
    }

    /// Canonicalizes the AND of `terms`, or returns `None` if nothing
    /// satisfies it. Terms come out sorted, with sorted, deduplicated values,
    /// at most one `∉` term per key, and no `∈` value also excluded.
    ///
    /// Every rewrite here also holds for multi-valued assignments, where `∈`
    /// means "some assigned value is in the set" and `∉` means "none is":
    /// - `k ∉ A ∧ k ∉ B` → `k ∉ A∪B`
    /// - `k ∈ P ∧ k ∉ N` → `k ∈ P∖N ∧ k ∉ N`; an empty `P∖N` is unsatisfiable.
    /// - `k ∈ A ∧ k ∈ B` with `A ⊆ B` → `k ∈ A`
    ///
    /// Other `∈` terms on one key are deliberately *not* intersected: with
    /// multi-valued keys, `tag ∈ {a} ∧ tag ∈ {b}` is satisfied by `{a, b}`.
    pub fn simplify<'a>(
        terms: impl IntoIterator<Item = &'a Term>,
    ) -> Option<Conjunction> {
        let (negative, positive): (Vec<&Term>, Vec<&Term>) =
            terms.into_iter().partition(|t| t.negated);

        // Merged, deduplicated and sorted as it is built.
        let mut excluded: BTreeMap<&str, BTreeSet<&Value>> = BTreeMap::new();
        for t in negative {
            excluded.entry(&t.key).or_default().extend(&t.values);
        }

        let positive = positive
            .into_iter()
            .map(|t| without(t, excluded.get(t.key.as_str())))
            .collect::<Option<Vec<_>>>()?;

        let mut out = drop_implied(positive);
        // `k ∉ {}` always holds, so it adds nothing.
        out.extend(excluded.into_iter().filter(|(_, vs)| !vs.is_empty()).map(
            |(key, vs)| Term::not_in(key, vs.into_iter().cloned().collect()),
        ));
        out.sort();
        Some(Conjunction { terms: out })
    }

    // TODO(#20): two `∈` terms on one key that `simplify` can't merge count
    // twice here, but the query side makes one match line per key, so the
    // conjunction never matches.
    /// Number of positive terms. This is the `k` bucket the conjunction is
    /// filed under. Negated terms don't count because they can only
    /// disqualify a match. An all-negative conjunction has size 0.
    pub fn size(&self) -> usize {
        self.terms.iter().filter(|t| !t.negated).count()
    }
}

/// `t`'s values minus `excluded`, sorted and deduplicated, or `None` if none
/// are left. With `excluded = {4}`:
///
/// ```text
/// age ∈ {5, 3, 4, 3}  →  Some(age ∈ {3, 5})
/// age ∈ {4}           →  None
/// ```
fn without(t: &Term, excluded: Option<&BTreeSet<&Value>>) -> Option<Term> {
    let values: BTreeSet<&Value> = t
        .values
        .iter()
        .filter(|v| excluded.is_none_or(|ex| !ex.contains(v)))
        .collect();
    (!values.is_empty())
        .then(|| Term::is_in(&t.key, values.into_iter().cloned().collect()))
}

/// Drops each `∈` term implied by a smaller one on its key (`A ⊆ B`).
/// Smallest first, so equal terms collapse to one:
///
/// ```text
/// b ∈ {2, 3}, b ∈ {2}, b ∈ {2}, tag ∈ {a}, tag ∈ {b}
///   →  b ∈ {2}, tag ∈ {a}, tag ∈ {b}
/// ```
///
/// `{a}` and `{b}` are incomparable, so both `tag` terms stay.
fn drop_implied(mut terms: Vec<Term>) -> Vec<Term> {
    terms.sort_by(|a, b| {
        (&a.key, a.values.len()).cmp(&(&b.key, b.values.len()))
    });
    let mut kept: Vec<Term> = Vec::with_capacity(terms.len());
    for t in terms {
        let implied = kept.iter().any(|k| {
            k.key == t.key && k.values.iter().all(|v| t.values.contains(v))
        });
        if !implied {
            kept.push(t);
        }
    }
    kept
}

/// Terms joined by `∧`; an empty conjunction prints as `true`.
impl fmt::Display for Conjunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.terms.is_empty() {
            return f.write_str("true");
        }
        let terms: Vec<String> =
            self.terms.iter().map(ToString::to_string).collect();
        f.write_str(&terms.join(" ∧ "))
    }
}

impl IntoIterator for Conjunction {
    type Item = Term;

    type IntoIter = std::vec::IntoIter<Term>;

    fn into_iter(self) -> Self::IntoIter {
        self.terms.into_iter()
    }
}
