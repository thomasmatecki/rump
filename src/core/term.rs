//! Predicates shared by the expression pipeline (which produces them) and
//! the index (which stores them).

use std::fmt;

use crate::core::value::Value;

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
}

/// A borrowed [`Term`]: what [`Conjunction::simplify`] reads, so a caller
/// whose terms keep their key elsewhere, such as a parsed expression's
/// attribute table, needn't build `Term`s first.
#[derive(Debug, Clone, Copy)]
pub struct TermRef<'a> {
    pub key: &'a str,
    pub negated: bool,
    pub values: &'a [Value],
}

impl<'a> From<&'a Term> for TermRef<'a> {
    fn from(t: &'a Term) -> Self {
        TermRef {
            key: &t.key,
            negated: t.negated,
            values: &t.values,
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
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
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
    /// multi-valued attributes, `tag ∈ {a} ∧ tag ∈ {b}` is satisfied by
    /// `{a, b}`.
    pub fn simplify<'a>(
        terms: impl IntoIterator<Item = impl Into<TermRef<'a>>>,
    ) -> Option<Conjunction> {
        let (negative, positive): (Vec<TermRef>, Vec<TermRef>) =
            terms.into_iter().map(Into::into).partition(|t| t.negated);

        // At most one `∉` term per key, sorted by key.
        let excluded = merge_exclusions(negative);
        let excluded_for = |key: &str| {
            excluded
                .binary_search_by(|t| t.key.as_str().cmp(key))
                .map_or(&[][..], |i| &excluded[i].values)
        };

        let positive = positive
            .into_iter()
            .map(|t| without(t, excluded_for(t.key)))
            .collect::<Option<Vec<_>>>()?;

        let mut out = drop_implied(positive);
        out.extend(excluded);
        out.sort();
        Some(Conjunction { terms: out })
    }

    // TODO(#20): two `∈` terms on one key that `simplify` can't merge count
    // twice here, but the query side makes one match line per attribute, so
    // the conjunction never matches.
    /// Number of positive terms. This is the `k` bucket the conjunction is
    /// filed under. Negated terms don't count because they can only
    /// disqualify a match. An all-negative conjunction has size 0.
    pub fn size(&self) -> usize {
        self.terms.iter().filter(|t| !t.negated).count()
    }
}

/// Sorts `values` and removes duplicates, in place.
fn canonical(mut values: Vec<Value>) -> Vec<Value> {
    values.sort_unstable();
    values.dedup();
    values
}

/// One `∉` term per key, sorted by key, holding the union of that key's
/// excluded values. `k ∉ {}` always holds, so it adds nothing and is dropped:
///
/// ```text
/// b ∉ {3}, a ∉ {2}, b ∉ {1, 3}, c ∉ {}  →  a ∉ {2}, b ∉ {1, 3}
/// ```
fn merge_exclusions(mut negative: Vec<TermRef>) -> Vec<Term> {
    negative.sort_by(|a, b| a.key.cmp(b.key));
    negative
        .chunk_by(|a, b| a.key == b.key)
        .map(|same_key| {
            let values = same_key.iter().flat_map(|t| t.values).cloned();
            Term::not_in(same_key[0].key, canonical(values.collect()))
        })
        .filter(|t| !t.values.is_empty())
        .collect()
}

/// `t`'s values minus `excluded` (sorted), sorted and deduplicated, or `None`
/// if none are left. With `excluded = {4}`:
///
/// ```text
/// age ∈ {5, 3, 4, 3}  →  Some(age ∈ {3, 5})
/// age ∈ {4}           →  None
/// ```
fn without(t: TermRef, excluded: &[Value]) -> Option<Term> {
    let values: Vec<Value> = t
        .values
        .iter()
        .filter(|v| excluded.binary_search(v).is_err())
        .cloned()
        .collect();
    (!values.is_empty()).then(|| Term::is_in(t.key, canonical(values)))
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
