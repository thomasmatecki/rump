//! Predicates shared by the expression pipeline (which produces them) and
//! the index (which stores them).

use std::collections::{HashMap, HashSet};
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
    pub fn new(key: &str, negated: bool, values: Vec<Value>) -> Self {
        Self {
            key: key.to_string(),
            negated,
            values,
        }
    }

    /// `key ∈ values`
    pub fn is_in(key: &str, values: Vec<Value>) -> Self {
        Self::new(key, false, values)
    }

    /// `key ∉ values`
    pub fn not_in(key: &str, values: Vec<Value>) -> Self {
        Self::new(key, true, values)
    }

    /// Flips `∈`/`∉`. This is how normalization pushes `NOT` into the leaves, so
    /// `BooleanExpr` never needs a negated leaf of its own.
    pub fn negate(&self) -> Self {
        Self {
            negated: !self.negated,
            ..self.clone()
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
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Conjunction {
    terms: Vec<Term>,
}

impl Conjunction {
    pub fn new(terms: Vec<Term>) -> Self {
        Conjunction { terms }
    }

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
        let terms: Vec<&Term> = terms.into_iter().collect();
        let mut excluded: HashMap<&str, HashSet<&Value>> = HashMap::new();
        for t in terms.iter().filter(|t| t.negated) {
            excluded.entry(&t.key).or_default().extend(&t.values);
        }

        let mut positive = Vec::with_capacity(terms.len());
        for t in terms.iter().filter(|t| !t.negated) {
            let ex = excluded.get(t.key.as_str());
            let mut values: Vec<Value> = t
                .values
                .iter()
                .filter(|v| ex.is_none_or(|ex| !ex.contains(v)))
                .cloned()
                .collect();
            if values.is_empty() {
                return None;
            }
            values.sort();
            values.dedup();
            positive.push(Term::is_in(&t.key, values));
        }
        // Drop each `∈` term implied by another on its key; of two equal
        // ones, keep the first.
        let mut out: Vec<Term> = positive
            .iter()
            .enumerate()
            .filter(|&(i, t)| {
                !positive.iter().enumerate().any(|(j, u)| {
                    j != i
                        && u.key == t.key
                        && u.values.iter().all(|v| t.values.contains(v))
                        && (u.values.len() < t.values.len() || j < i)
                })
            })
            .map(|(_, t)| t.clone())
            .collect();
        for (key, values) in excluded {
            // `k ∉ {}` always holds, so it adds nothing.
            if !values.is_empty() {
                let mut values: Vec<Value> =
                    values.into_iter().cloned().collect();
                values.sort();
                out.push(Term::not_in(key, values));
            }
        }

        out.sort();
        Some(Conjunction::new(out))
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
