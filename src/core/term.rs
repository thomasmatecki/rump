//! Terms and conjunctions, shared by the expression pipeline (which
//! produces them) and the index (which stores them).

use std::fmt;

use crate::core::schema::{DifferingTypes, Type};
use crate::core::value::{Value, ValueRef};

/// What a [`Term`] applies to its key, the `P` of `Term<K, P>`: a [`Set`]
/// the key's value must be in, or `()` for an atom. An `∈` term holds if
/// some value of its key satisfies it, an `∉` term if none does.
///
/// Its methods are the logic [`Conjunction::simplify`] rewrites terms on
/// one key by: disjunction, `p ∧ ¬q` and implication, with no conjunction
/// or negation of their own.
pub trait Predicate: Ord + Clone {
    /// One predicate that holds wherever one of `predicates` does, so one
    /// `∉` term on a key stands for all of them, or `None` if they hold
    /// nowhere and the `∉` term always holds.
    fn union<'a>(
        predicates: impl IntoIterator<Item = &'a Self>,
    ) -> Option<Self>
    where
        Self: 'a;

    /// `self ∧ ¬excluded`, in canonical form, or `None` if it holds
    /// nowhere and an `∈` term on it can't hold.
    fn without(&self, excluded: Option<&Self>) -> Option<Self>;

    /// How many values it holds for. One that implies another never holds
    /// for more, so sorting by this puts each before any it strictly
    /// implies.
    fn count(&self) -> u128;

    /// Whether it implies `other`: holds only where `other` does. May miss
    /// an implication, which only leaves a term in place.
    fn is_subset(&self, other: &Self) -> bool;
}

/// A literal on a single key: `key` satisfies `predicate`, or doesn't when
/// `negated` is set. Keys are field names and predicates are [`Set`]s,
/// `key ∈ set` or `key ∉ set`, unless `K` and `P` say otherwise.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Term<K = String, P = Set> {
    pub key: K,
    pub negated: bool,
    pub predicate: P,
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
            predicate: Set::of(values),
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

    /// `key op value`, as the integers it admits: `age > 20` is
    /// `age ∈ [21, MAX]`. One nothing satisfies, such as `age > MAX`, is
    /// `age ∈ {}`.
    pub fn compare(key: impl Into<String>, op: Comparison, value: i64) -> Self {
        let mut term = Self::is_in(key, Vec::new());
        term.predicate.ranges.extend(op.interval(value));
        term
    }
}

impl<K> Term<K> {
    /// Whether `value` is in the term's set, ignoring `negated`.
    pub fn contains(&self, value: ValueRef<'_>) -> bool {
        self.predicate.contains(value)
    }

    /// The one type of the set's members, or `None` if it has none.
    pub fn ty(&self) -> Result<Option<Type>, DifferingTypes> {
        self.predicate.ty()
    }
}

/// e.g. `age ∉ {3, 4}`, `age ∈ [21, 29]` or `age ∈ {5} ∪ [21, +∞)`.
impl<K: fmt::Display> fmt::Display for Term<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let op = if self.negated { "∉" } else { "∈" };
        write!(f, "{} {op} {}", self.key, self.predicate)
    }
}

/// An atom as a literal: `x` or `¬x`.
impl<K: fmt::Display> fmt::Display for Term<K, ()> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let not = if self.negated { "¬" } else { "" };
        write!(f, "{not}{}", self.key)
    }
}

/// A set of values, as a predicate: whether a key has a value in `values`,
/// or in one of `ranges`.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Set {
    pub values: Vec<Value>,
    /// From ordering comparisons: `age > 20` is `age ∈ [21, MAX]`.
    pub ranges: Vec<Interval>,
}

impl Set {
    /// The set `values`, with no ranges.
    pub fn of(values: Vec<Value>) -> Self {
        Self {
            values,
            ranges: Vec::new(),
        }
    }

    /// Whether `value` is in the set.
    pub fn contains(&self, value: ValueRef<'_>) -> bool {
        set_contains(&self.values, &self.ranges, value)
    }

    /// The one type of the set's members, or `None` if it has none. Ranges
    /// hold integers.
    pub fn ty(&self) -> Result<Option<Type>, DifferingTypes> {
        let values = Type::of(&self.values)?;
        if self.ranges.is_empty() {
            return Ok(values);
        }
        match values {
            Some(Type::String) => Err(DifferingTypes {
                first: Type::String,
                other: Type::Integer,
            }),
            _ => Ok(Some(Type::Integer)),
        }
    }
}

/// e.g. `{3, 4}`, `[21, 29]` or `{5} ∪ [21, +∞)`; the empty set is `{}`.
impl fmt::Display for Set {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts: Vec<String> = Vec::new();
        if !self.values.is_empty() || self.ranges.is_empty() {
            let values: Vec<String> =
                self.values.iter().map(ToString::to_string).collect();
            parts.push(format!("{{{}}}", values.join(", ")));
        }
        parts.extend(self.ranges.iter().map(ToString::to_string));
        f.write_str(&parts.join(" ∪ "))
    }
}

impl Predicate for Set {
    /// e.g. `{3}`, `{1, 3}`, `{}`  →  `{1, 3}`; `{}` alone is `None`.
    fn union<'a>(
        predicates: impl IntoIterator<Item = &'a Self>,
    ) -> Option<Self> {
        let (mut values, mut ranges) = (Vec::new(), Vec::new());
        for t in predicates {
            values.extend_from_slice(&t.values);
            ranges.extend_from_slice(&t.ranges);
        }
        let (values, ranges) = canonical(values, ranges);
        (!values.is_empty() || !ranges.is_empty())
            .then_some(Self { values, ranges })
    }

    /// With `excluded = {4}`:
    ///
    /// ```text
    /// {5, 3, 4, 3}  →  Some({3, 5})
    /// {4}           →  None
    /// [1, 9]        →  Some([1, 3] ∪ [5, 9])
    /// ```
    fn without(&self, excluded: Option<&Self>) -> Option<Self> {
        let (values, ranges) = match excluded {
            None => (self.values.clone(), self.ranges.clone()),
            Some(e) => (
                self.values
                    .iter()
                    .filter(|v| !e.contains(v.as_ref()))
                    .cloned()
                    .collect(),
                subtract(&self.ranges, e),
            ),
        };
        let (values, ranges) = canonical(values, ranges);
        (!values.is_empty() || !ranges.is_empty())
            .then_some(Self { values, ranges })
    }

    fn count(&self) -> u128 {
        self.values.len() as u128
            + self.ranges.iter().map(|r| r.len()).sum::<u128>()
    }

    /// A range counts only if one range of `other` holds it all, so this
    /// misses a subset that `other` covers piecewise.
    fn is_subset(&self, other: &Self) -> bool {
        self.values.iter().all(|v| other.contains(v.as_ref()))
            && self.ranges.iter().all(|r| {
                other.ranges.iter().any(|s| s.lo <= r.lo && r.hi <= s.hi)
            })
    }
}

/// An atom: the key is a proposition, which `x` asserts and `¬x` denies,
/// with nothing to apply to it: the trivial predicate. `x ∧ x` is `x` and
/// `x ∧ ¬x` is unsatisfiable.
impl Predicate for () {
    fn union<'a>(
        predicates: impl IntoIterator<Item = &'a Self>,
    ) -> Option<Self> {
        predicates.into_iter().next().copied()
    }

    fn without(&self, excluded: Option<&Self>) -> Option<Self> {
        excluded.is_none().then_some(())
    }

    fn count(&self) -> u128 {
        1
    }

    fn is_subset(&self, _: &Self) -> bool {
        true
    }
}

/// `<`, `<=`, `>` or `>=`, between a field and an integer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comparison {
    Lt,
    Le,
    Gt,
    Ge,
}

impl Comparison {
    /// The same comparison with its sides swapped: `3 < age` is `age > 3`.
    pub fn mirrored(self) -> Self {
        match self {
            Comparison::Lt => Comparison::Gt,
            Comparison::Le => Comparison::Ge,
            Comparison::Gt => Comparison::Lt,
            Comparison::Ge => Comparison::Le,
        }
    }

    /// The integers `x` with `x op value`, or `None` if there are none
    /// (`x < MIN`, `x > MAX`).
    fn interval(self, value: i64) -> Option<Interval> {
        match self {
            Comparison::Lt => Interval::new(i64::MIN, value.checked_sub(1)?),
            Comparison::Le => Interval::new(i64::MIN, value),
            Comparison::Gt => Interval::new(value.checked_add(1)?, i64::MAX),
            Comparison::Ge => Interval::new(value, i64::MAX),
        }
    }
}

/// The integers `lo..=hi`, never empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Interval {
    lo: i64,
    hi: i64,
}

impl Interval {
    /// `None` if `lo > hi`.
    pub fn new(lo: i64, hi: i64) -> Option<Self> {
        (lo <= hi).then_some(Self { lo, hi })
    }

    pub fn lo(self) -> i64 {
        self.lo
    }

    pub fn hi(self) -> i64 {
        self.hi
    }

    pub fn contains(self, v: i64) -> bool {
        self.lo <= v && v <= self.hi
    }

    /// How many integers it holds: up to 2⁶⁴, so a `u128`.
    fn len(self) -> u128 {
        (self.hi as i128 - self.lo as i128 + 1) as u128
    }
}

/// `[21, 29]`; an end at `MIN` or `MAX` prints as an infinity, `[21, +∞)`.
impl fmt::Display for Interval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.lo, self.hi) {
            (i64::MIN, i64::MAX) => f.write_str("(-∞, +∞)"),
            (i64::MIN, hi) => write!(f, "(-∞, {hi}]"),
            (lo, i64::MAX) => write!(f, "[{lo}, +∞)"),
            (lo, hi) => write!(f, "[{lo}, {hi}]"),
        }
    }
}

/// One disjunct of a DNF, and the unit the index stores and returns.
///
/// Always in [simplified](Self::simplify) form, which is its only
/// constructor, so the index can post one as is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Conjunction<K, P = Set> {
    terms: Vec<Term<K, P>>,
}

impl<K, P> Conjunction<K, P> {
    pub fn terms(&self) -> &[Term<K, P>] {
        &self.terms
    }

    /// Number of positive terms. This is the `k` bucket the conjunction is
    /// filed under. Negated terms don't count because they can only
    /// disqualify a match. An all-negative conjunction has size 0. Two `∈`
    /// terms on one key count twice: the index gives each its own match
    /// line.
    pub fn size(&self) -> usize {
        self.terms.iter().filter(|t| !t.negated).count()
    }
}

impl<K: Ord + Clone, P: Predicate> Conjunction<K, P> {
    /// Canonicalizes the AND of `terms`, or returns `None` if nothing
    /// satisfies it. Terms come out sorted, with sorted, deduplicated values,
    /// at most one `∉` term per key, and no `∈` value also excluded.
    ///
    /// Every rewrite here also holds for multi-valued assignments, where `∈`
    /// means "some assigned value is in the set" and `∉` means "none is".
    /// Sets are values and integer ranges together:
    /// - `k ∉ A ∧ k ∉ B` → `k ∉ A∪B`
    /// - `k ∈ P ∧ k ∉ N` → `k ∈ P∖N ∧ k ∉ N`; an empty `P∖N` is unsatisfiable.
    /// - `k ∈ A ∧ k ∈ B` with `A ⊆ B` → `k ∈ A`
    ///
    /// Other `∈` terms on one key are deliberately *not* intersected: with
    /// multi-valued attributes, `tag ∈ {a} ∧ tag ∈ {b}` is satisfied by
    /// `{a, b}`, and `age > 20 ∧ age < 30` by `{10, 40}`.
    pub fn simplify<'a>(
        terms: impl IntoIterator<Item = &'a Term<K, P>>,
    ) -> Option<Conjunction<K, P>>
    where
        K: 'a,
        P: 'a,
    {
        let (negative, positive): (Vec<_>, Vec<_>) =
            terms.into_iter().partition(|t| t.negated);

        // At most one `∉` term per key, sorted by key.
        let excluded = merge_exclusions(negative);
        let excluded_for = |key: &K| {
            excluded
                .binary_search_by(|t| t.key.cmp(key))
                .ok()
                .map(|i| &excluded[i])
        };

        let positive = positive
            .into_iter()
            .map(|t| {
                let excluded = excluded_for(&t.key).map(|e| &e.predicate);
                Some(Term {
                    key: t.key.clone(),
                    negated: false,
                    predicate: t.predicate.without(excluded)?,
                })
            })
            .collect::<Option<Vec<_>>>()?;

        let mut out = drop_implied(positive);
        out.extend(excluded);
        out.sort();
        Some(Conjunction { terms: out })
    }
}

/// Terms joined by `∧`; an empty conjunction prints as `true`.
impl<K, P> fmt::Display for Conjunction<K, P>
where
    Term<K, P>: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.terms.is_empty() {
            return f.write_str("true");
        }
        let terms: Vec<String> =
            self.terms.iter().map(ToString::to_string).collect();
        f.write_str(&terms.join(" ∧ "))
    }
}

/// Whether `value` is in `values` or one of `ranges`.
fn set_contains(
    values: &[Value],
    ranges: &[Interval],
    value: ValueRef<'_>,
) -> bool {
    values.iter().any(|v| v.as_ref() == value)
        || matches!(value, ValueRef::Integer(i)
            if ranges.iter().any(|r| r.contains(i)))
}

/// The set `values ∪ ranges` in canonical form: ranges sorted and merged
/// where they overlap or touch, a one-integer range as a value, and values
/// sorted, deduplicated and outside every range.
///
/// ```text
/// {7, 3, 3, 25}, [26, 29], [20, 27], [40, 40]  →  {3, 7, 40}, [20, 29]
/// ```
fn canonical(
    mut values: Vec<Value>,
    ranges: Vec<Interval>,
) -> (Vec<Value>, Vec<Interval>) {
    let mut ranges = merge(ranges);
    ranges.retain(|r| {
        let wide = r.lo < r.hi;
        if !wide {
            values.push(Value::Integer(r.lo));
        }
        wide
    });
    values.retain(|v| {
        !matches!(v, Value::Integer(i) if ranges.iter().any(|r| r.contains(*i)))
    });
    values.sort_unstable();
    values.dedup();
    (values, ranges)
}

/// `ranges` sorted, with any that overlap or touch joined.
fn merge(mut ranges: Vec<Interval>) -> Vec<Interval> {
    ranges.sort_unstable();
    let mut out: Vec<Interval> = Vec::with_capacity(ranges.len());
    for r in ranges {
        match out.last_mut() {
            Some(last) if r.lo <= last.hi.saturating_add(1) => {
                last.hi = last.hi.max(r.hi);
            }
            _ => out.push(r),
        }
    }
    out
}

/// `ranges` minus the integers in `excluded`, which may split a range:
///
/// ```text
/// [21, 29] minus {25}, [28, 40]  →  [21, 24], [26, 27]
/// ```
fn subtract(ranges: &[Interval], excluded: &Set) -> Vec<Interval> {
    let points = excluded.values.iter().filter_map(|v| match v {
        Value::Integer(i) => Some(Interval { lo: *i, hi: *i }),
        Value::String(_) => None,
    });
    let cuts = merge(excluded.ranges.iter().copied().chain(points).collect());
    let mut out = Vec::new();
    for &r in ranges {
        // The part of `r` from `lo` up is still to place; `None` once a cut
        // reaches `MAX`.
        let mut lo = Some(r.lo);
        for c in cuts.iter().filter(|c| c.hi >= r.lo && c.lo <= r.hi) {
            let Some(from) = lo else { break };
            if c.lo > from {
                out.push(Interval {
                    lo: from,
                    hi: c.lo - 1,
                });
            }
            lo = c.hi.checked_add(1).map(|next| next.max(from));
        }
        if let Some(from) = lo.filter(|&from| from <= r.hi) {
            out.push(Interval { lo: from, hi: r.hi });
        }
    }
    out
}

/// One `∉` term per key, sorted by key, holding the union of that key's
/// excluded sets. `k ∉ {}` always holds, so it adds nothing and is dropped:
///
/// ```text
/// b ∉ {3}, a ∉ {2}, b ∉ {1, 3}, c ∉ {}  →  a ∉ {2}, b ∉ {1, 3}
/// ```
fn merge_exclusions<K: Ord + Clone, P: Predicate>(
    mut negative: Vec<&Term<K, P>>,
) -> Vec<Term<K, P>> {
    negative.sort_by(|a, b| a.key.cmp(&b.key));
    negative
        .chunk_by(|a, b| a.key == b.key)
        .filter_map(|same_key| {
            Some(Term {
                key: same_key[0].key.clone(),
                negated: true,
                predicate: P::union(same_key.iter().map(|t| &t.predicate))?,
            })
        })
        .collect()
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
fn drop_implied<K: Ord, P: Predicate>(
    mut terms: Vec<Term<K, P>>,
) -> Vec<Term<K, P>> {
    terms.sort_by(|a, b| {
        (&a.key, a.predicate.count()).cmp(&(&b.key, b.predicate.count()))
    });
    let mut kept: Vec<Term<K, P>> = Vec::with_capacity(terms.len());
    for t in terms {
        let implied = kept
            .iter()
            .any(|k| k.key == t.key && k.predicate.is_subset(&t.predicate));
        if !implied {
            kept.push(t);
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn iv(lo: i64, hi: i64) -> Interval {
        Interval::new(lo, hi).unwrap()
    }

    /// `key ∈ values ∪ ranges`.
    fn set(values: &[i64], ranges: &[(i64, i64)]) -> Term {
        let mut term =
            Term::is_in("age", values.iter().map(|&v| v.into()).collect());
        term.predicate.ranges =
            ranges.iter().map(|&(lo, hi)| iv(lo, hi)).collect();
        term
    }

    #[test]
    fn comparison_bounds() {
        let cases = [
            (Comparison::Lt, 0, Some((i64::MIN, -1))),
            (Comparison::Le, 0, Some((i64::MIN, 0))),
            (Comparison::Gt, 0, Some((1, i64::MAX))),
            (Comparison::Ge, 0, Some((0, i64::MAX))),
            (Comparison::Lt, i64::MIN, None),
            (Comparison::Gt, i64::MAX, None),
            (Comparison::Le, i64::MIN, Some((i64::MIN, i64::MIN))),
        ];
        for (op, v, want) in cases {
            assert_eq!(op.interval(v), want.map(|(lo, hi)| iv(lo, hi)));
        }
    }

    #[test]
    fn canonical_merges_ranges_and_absorbs_values() {
        let values = [7, 3, 3, 25].map(Value::from).to_vec();
        let ranges = vec![iv(26, 29), iv(20, 27), iv(40, 40)];
        assert_eq!(
            canonical(values, ranges),
            ([3, 7, 40].map(Value::from).to_vec(), vec![iv(20, 29)])
        );
    }

    #[test]
    fn merge_joins_touching_ranges_up_to_max() {
        assert_eq!(
            merge(vec![iv(5, i64::MAX), iv(1, 4), iv(i64::MIN, -10)]),
            [iv(i64::MIN, -10), iv(1, i64::MAX)]
        );
    }

    #[test]
    fn subtract_splits_ranges() {
        assert_eq!(
            subtract(&[iv(21, 29)], &set(&[25], &[(28, 40)]).predicate),
            [iv(21, 24), iv(26, 27)]
        );
        assert_eq!(
            subtract(
                &[iv(0, i64::MAX)],
                &set(&[i64::MAX], &[(10, 20)]).predicate
            ),
            [iv(0, 9), iv(21, i64::MAX - 1)]
        );
        assert_eq!(
            subtract(&[iv(1, 9)], &set(&[], &[(0, i64::MAX)]).predicate),
            []
        );
    }

    #[test]
    fn without_reduces_a_range_to_values() {
        let t = set(&[], &[(1, 3)]).predicate;
        let excluded = set(&[2], &[]).predicate;
        assert_eq!(
            t.without(Some(&excluded)),
            Some(set(&[1, 3], &[]).predicate)
        );
        assert_eq!(t.without(Some(&set(&[], &[(0, 5)]).predicate)), None);
    }

    #[test]
    fn subset_requires_one_range_to_hold_a_range() {
        let is_subset = |a: Term, b: Term| a.predicate.is_subset(&b.predicate);
        assert!(is_subset(set(&[4], &[(5, 6)]), set(&[], &[(1, 9)])));
        assert!(!is_subset(set(&[], &[(1, 9)]), set(&[], &[(1, 8)])));
        // Covered piecewise, so missed: the term just stays.
        assert!(!is_subset(set(&[], &[(1, 3)]), set(&[1, 2, 3], &[])));
    }

    #[test]
    fn term_display() {
        assert_eq!(set(&[], &[(21, 29)]).to_string(), "age ∈ [21, 29]");
        assert_eq!(
            set(&[5], &[(21, i64::MAX)]).to_string(),
            "age ∈ {5} ∪ [21, +∞)"
        );
        assert_eq!(set(&[], &[]).to_string(), "age ∈ {}");
        let mut excluded = set(&[], &[(i64::MIN, 0)]);
        excluded.negated = true;
        assert_eq!(excluded.to_string(), "age ∉ (-∞, 0]");
    }

    /// `x`, or `¬x` when `negated`.
    fn atom(key: u32, negated: bool) -> Term<u32, ()> {
        Term {
            key,
            negated,
            predicate: (),
        }
    }

    #[test]
    fn atoms_simplify_as_literals() {
        let simplify = |terms: &[Term<u32, ()>]| {
            Conjunction::simplify(terms).map(|c| c.to_string())
        };
        let (x1, x2) = (atom(1, false), atom(2, false));
        let (not_x1, not_x2) = (atom(1, true), atom(2, true));
        assert_eq!(
            simplify(&[x2.clone(), x1.clone(), x2.clone()]),
            Some("1 ∧ 2".to_string())
        );
        assert_eq!(
            simplify(&[not_x2.clone(), x1.clone(), not_x2]),
            Some("1 ∧ ¬2".to_string())
        );
        assert_eq!(simplify(&[x1, x2, not_x1]), None);
        assert_eq!(simplify(&[]), Some("true".to_string()));
    }

    #[test]
    fn term_type_includes_ranges() {
        assert_eq!(set(&[], &[(1, 2)]).ty(), Ok(Some(Type::Integer)));
        let mut mixed = Term::is_in("age", vec![Value::from("x")]);
        mixed.predicate.ranges.push(iv(1, 2));
        assert!(mixed.ty().is_err());
    }
}
