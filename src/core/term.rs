//! Predicates shared by the expression pipeline (which produces them) and
//! the index (which stores them).

use std::fmt;

use crate::core::decimal::{Decimal, ScaleError, integer_at_scale};
use crate::core::schema::{DifferingTypes, Type};
use crate::core::value::{Value, ValueRef};

/// A membership predicate on a single key: `key ∈ set`, or `key ∉ set` when
/// `negated` is set. The set is `values` together with every integer in
/// `ranges`. Keys are field names unless `K` says otherwise.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Term<K = String> {
    pub key: K,
    pub negated: bool,
    pub values: Vec<Value>,
    /// From ordering comparisons: `age > 20` is `age ∈ [21, MAX]`.
    pub ranges: Vec<Interval>,
}

/// Why [`Term::bind`] failed: a value in the set that the decimal field
/// can't hold, with a nonzero digit past its scale or too large for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unscalable {
    pub value: Value,
    pub error: ScaleError,
}

impl Term {
    /// Takes the key by value, so a caller that owns a `String` (the
    /// grammar does) moves it in rather than copying it.
    pub fn new(
        key: impl Into<String>,
        negated: bool,
        values: Vec<Value>,
        ranges: Vec<Interval>,
    ) -> Self {
        Self {
            key: key.into(),
            negated,
            values,
            ranges,
        }
    }

    /// `key ∈ values`
    pub fn is_in(key: impl Into<String>, values: Vec<Value>) -> Self {
        Self::new(key, false, values, Vec::new())
    }

    /// `key ∉ values`
    pub fn not_in(key: impl Into<String>, values: Vec<Value>) -> Self {
        Self::new(key, true, values, Vec::new())
    }

    /// `key op value`, as the integers it admits: `age > 20` is
    /// `age ∈ [21, MAX]`. One nothing satisfies, such as `age > MAX`, is
    /// `age ∈ {}`. On a decimal field it binds to the decimals it admits,
    /// `age ∈ [20.000001, MAX]`: see [`Scale`].
    pub fn compare(key: impl Into<String>, op: Comparison, value: i64) -> Self {
        let mut term = Self::is_in(key, Vec::new());
        term.ranges.extend(op.interval(value));
        term
    }

    /// `key op value` for a decimal `value`, kept as written until it's
    /// bound to a field, whose scale decides how it rounds: `price < 9.995`
    /// binds to `price ∈ [MIN, 9.99]` on a field of scale 2.
    pub fn compare_decimal(
        key: impl Into<String>,
        op: Comparison,
        value: Decimal,
    ) -> Self {
        let mut term = Self::is_in(key, Vec::new());
        term.ranges.push(op.decimal_interval(value));
        term
    }

    /// `key BETWEEN lo AND hi`, `key ∈ [lo, hi]` (or `∉` when `negated`),
    /// both ends included. With `lo > hi` it's `key ∈ {}`, as in SQL.
    pub fn between(
        key: impl Into<String>,
        negated: bool,
        lo: i64,
        hi: i64,
    ) -> Self {
        let ranges = Interval::new(lo, hi).into_iter().collect();
        Self::new(key, negated, Vec::new(), ranges)
    }

    /// `key BETWEEN lo AND hi` with decimal bounds of the same places,
    /// kept as written until it's bound to a field, which rounds each end
    /// inward to its scale. With `lo > hi` it's `key ∈ {}`.
    pub fn between_decimal(
        key: impl Into<String>,
        negated: bool,
        lo: Decimal,
        hi: Decimal,
    ) -> Self {
        debug_assert_eq!(lo.places(), hi.places());
        let ranges = Interval::decimal(lo.digits(), hi.digits(), lo.places())
            .into_iter()
            .collect();
        Self::new(key, negated, Vec::new(), ranges)
    }
}

impl<K> Term<K> {
    /// Whether `value` is in the term's set, ignoring `negated`.
    pub fn contains(&self, value: ValueRef<'_>) -> bool {
        set_contains(&self.values, &self.ranges, value)
    }

    /// The one type of the set's members, or `None` if it has none: see
    /// [`Type::join`]. Ranges hold integers, or decimals if their bounds
    /// were.
    pub fn ty(&self) -> Result<Option<Type>, DifferingTypes> {
        let ranges = self.ranges.iter().map(|r| r.ty());
        let mut types =
            self.values.iter().map(|v| v.as_ref().ty()).chain(ranges);
        let Some(first) = types.next() else {
            return Ok(None);
        };
        types
            .try_fold(first, |ty, other| {
                ty.join(other).ok_or(DifferingTypes { first: ty, other })
            })
            .map(Some)
    }

    /// The term as its field of type `field` stores it, once the schema has
    /// checked that the field [accepts](Type::accepts) its values. On a
    /// decimal field that's units of its scale, as `Integer`s: values
    /// scaled, and each range's ends resolved as [`Scale`] says, so the
    /// index only ever sees integers. On an integer field, each range is
    /// closed.
    ///
    /// Fails on a value a decimal field can't hold: one with a nonzero
    /// digit past its scale, which no stored value can equal, or too large.
    /// A range past what one can hold is cut to fit, or dropped if nothing
    /// is left.
    pub fn bind(self, field: Type) -> Result<Self, Unscalable> {
        // In place: binding runs on every term of every `INSERT`.
        let mut term = self;
        if let Some(scale) = field.scale() {
            for v in &mut term.values {
                let units = match *v {
                    Value::Integer(i) => {
                        integer_at_scale(i, scale).ok_or(ScaleError::TooLarge)
                    }
                    Value::Decimal(d) => d.at_scale(scale),
                    _ => continue,
                };
                match units {
                    Ok(units) => *v = Value::Integer(units),
                    Err(error) => {
                        return Err(Unscalable {
                            value: v.clone(),
                            error,
                        });
                    }
                }
            }
        }
        term.ranges.retain_mut(|r| match r.bind(field) {
            Some(bound) => {
                *r = bound;
                true
            }
            None => false,
        });
        Ok(term)
    }
}

/// e.g. `age ∉ {3, 4}`, `age ∈ [21, 29]` or `age ∈ {5} ∪ [21, +∞)`.
impl<K: fmt::Display> fmt::Display for Term<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let op = if self.negated { "∉" } else { "∈" };
        let mut parts: Vec<String> = Vec::new();
        if !self.values.is_empty() || self.ranges.is_empty() {
            let values: Vec<String> =
                self.values.iter().map(ToString::to_string).collect();
            parts.push(format!("{{{}}}", values.join(", ")));
        }
        parts.extend(self.ranges.iter().map(ToString::to_string));
        write!(f, "{} {op} {}", self.key, parts.join(" ∪ "))
    }
}

/// `<`, `<=`, `>` or `>=`, between a field and a number.
#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// (`x < MIN`, `x > MAX`). A strict comparison's end is open: see
    /// [`Scale`].
    fn interval(self, value: i64) -> Option<Interval> {
        let open = |lo, hi, open_lo, open_hi| {
            Interval::new(lo, hi).map(|r| Interval {
                scale: Scale::Integer { open_lo, open_hi },
                ..r
            })
        };
        match self {
            Comparison::Lt => {
                open(i64::MIN, value.checked_sub(1)?, false, true)
            }
            Comparison::Le => Interval::new(i64::MIN, value),
            Comparison::Gt => {
                open(value.checked_add(1)?, i64::MAX, true, false)
            }
            Comparison::Ge => Interval::new(value, i64::MAX),
        }
    }

    /// The decimals `x` with `x op value`, `value` as written and a strict
    /// comparison's end open, for binding to round at the field's scale.
    fn decimal_interval(self, value: Decimal) -> Interval {
        let (v, places) = (value.digits(), value.places());
        let (lo, hi, open_lo, open_hi) = match self {
            Comparison::Lt => (i64::MIN, v, false, true),
            Comparison::Le => (i64::MIN, v, false, false),
            Comparison::Gt => (v, i64::MAX, true, false),
            Comparison::Ge => (v, i64::MAX, false, false),
        };
        Interval {
            lo,
            hi,
            scale: Scale::Decimal {
                places,
                open_lo,
                open_hi,
            },
        }
    }
}

/// How an [`Interval`]'s ends were written, which decides what they mean
/// on a decimal field. [`Term::bind`] resolves it once the field's type and
/// scale are known, after which every interval is closed integers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Scale {
    /// Integers. An open end came from a strict comparison: `x > 9` is
    /// `[10, +∞)` with `lo` open, the same integers as `x >= 10`, but on a
    /// decimal field of scale 2 it binds to `[9.01, +∞)`, not `[10.00, +∞)`.
    Integer { open_lo: bool, open_hi: bool },
    /// Decimal bounds as written, each end the digits of a decimal of
    /// `places` places, and open if from a strict comparison: `x > 9.5` is
    /// `95` open at 1 place. Binding rounds each end inward to the field's
    /// scale: `x > 9.5` is `[9.51, +∞)` at scale 2, `x > 9.55` at scale 1
    /// is `[9.6, +∞)`. An infinite end is `MIN` or `MAX`, which no 18-digit
    /// decimal's digits reach.
    Decimal {
        places: u8,
        open_lo: bool,
        open_hi: bool,
    },
}

impl Default for Scale {
    fn default() -> Self {
        Scale::Integer {
            open_lo: false,
            open_hi: false,
        }
    }
}

/// The integers `lo..=hi`, never empty. Until its term is bound, `scale`
/// says how they were written: see [`Scale`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Interval {
    lo: i64,
    hi: i64,
    scale: Scale,
}

impl Interval {
    /// Closed integers, or `None` if `lo > hi`.
    pub fn new(lo: i64, hi: i64) -> Option<Self> {
        (lo <= hi).then(|| Self::closed(lo, hi))
    }

    /// Closed decimal ends, the digits of decimals of `places` places, or
    /// `None` if `lo > hi`.
    pub fn decimal(lo: i64, hi: i64, places: u8) -> Option<Self> {
        (lo <= hi).then_some(Self {
            lo,
            hi,
            scale: Scale::Decimal {
                places,
                open_lo: false,
                open_hi: false,
            },
        })
    }

    /// `lo..=hi` as closed integers, `lo <= hi` unchecked.
    fn closed(lo: i64, hi: i64) -> Self {
        Self {
            lo,
            hi,
            scale: Scale::default(),
        }
    }

    pub fn scale(self) -> Scale {
        self.scale
    }

    /// With the given scale, for the wire decoder.
    pub fn with_scale(self, scale: Scale) -> Self {
        Self { scale, ..self }
    }

    /// The type of what it holds: decimals of its bounds' places if they
    /// were decimals.
    fn ty(self) -> Type {
        match self.scale {
            Scale::Integer { .. } => Type::Integer,
            Scale::Decimal { places, .. } => Type::Decimal { scale: places },
        }
    }

    /// As closed integers on a field of type `field`, in units of its
    /// scale, 0 for any field but a decimal one. Each end is a bound `b`,
    /// rounded inward: a closed low end is the least unit at or above `b`,
    /// an open one the least above it, and the high end likewise down. So
    /// `x > 9` at scale 2 is `[9.01, +∞)`, and `x <= 9.555` at scale 2 is
    /// `(-∞, 9.55]`. An infinite end stays infinite. `None` if nothing the
    /// field can hold is left.
    fn bind(self, field: Type) -> Option<Self> {
        let scale = match (field.scale(), self.scale) {
            // Integers on an integer field: the ends are already the
            // integers they admit. Most ranges, so no arithmetic.
            (None, Scale::Integer { .. }) => {
                return Some(Self::closed(self.lo, self.hi));
            }
            (scale, _) => scale.unwrap_or(0),
        };
        // Each end as the bound it was written as, `num / 10^places`: an
        // open integer end was stored one past its bound.
        let (places, open_lo, open_hi, lo, hi) = match self.scale {
            Scale::Integer { open_lo, open_hi } => (
                0,
                open_lo,
                open_hi,
                i128::from(self.lo) - i128::from(open_lo),
                i128::from(self.hi) + i128::from(open_hi),
            ),
            Scale::Decimal {
                places,
                open_lo,
                open_hi,
            } => (places, open_lo, open_hi, self.lo.into(), self.hi.into()),
        };
        // `num / 10^places` in units of `10^-scale`, as floor and ceiling.
        let rounded = |num: i128| {
            let (num, den) = if scale >= places {
                (num * 10_i128.pow(u32::from(scale - places)), 1)
            } else {
                (num, 10_i128.pow(u32::from(places - scale)))
            };
            let floor = num.div_euclid(den);
            (floor, floor + i128::from(num.rem_euclid(den) != 0))
        };
        let lo = match self.lo {
            i64::MIN => i128::from(i64::MIN),
            _ => match rounded(lo) {
                (floor, _) if open_lo => floor + 1,
                (_, ceil) => ceil,
            },
        };
        let hi = match self.hi {
            i64::MAX => i128::from(i64::MAX),
            _ => match rounded(hi) {
                (_, ceil) if open_hi => ceil - 1,
                (floor, _) => floor,
            },
        };
        let fit = |v: i128| v.clamp(i64::MIN.into(), i64::MAX.into()) as i64;
        (lo <= hi && lo <= i64::MAX.into() && hi >= i64::MIN.into())
            .then(|| Self::closed(fit(lo), fit(hi)))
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
/// An open end prints as its comparison's bound, `(20, +∞)` for `> 20`,
/// and decimal ends as written, `(9.50, +∞)`.
impl fmt::Display for Interval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (open_lo, open_hi) = match self.scale {
            Scale::Integer { open_lo, open_hi }
            | Scale::Decimal {
                open_lo, open_hi, ..
            } => (open_lo, open_hi),
        };
        let end = |v: i64, open: bool, step: i64| match self.scale {
            Scale::Decimal { places, .. } => Decimal::new(v, places)
                .map_or_else(|| v.to_string(), |d| d.to_string()),
            Scale::Integer { .. } if open => (v - step).to_string(),
            Scale::Integer { .. } => v.to_string(),
        };
        let lo = match self.lo {
            i64::MIN => "(-∞".to_string(),
            v => format!(
                "{}{}",
                if open_lo { "(" } else { "[" },
                end(v, open_lo, 1)
            ),
        };
        let hi = match self.hi {
            i64::MAX => "+∞)".to_string(),
            v => format!(
                "{}{}",
                end(v, open_hi, -1),
                if open_hi { ")" } else { "]" }
            ),
        };
        write!(f, "{lo}, {hi}")
    }
}

/// One disjunct of a DNF, and the unit the index stores and returns.
///
/// Always in [simplified](Self::simplify) form, which is its only
/// constructor, so the index can post one as is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Conjunction<K> {
    terms: Vec<Term<K>>,
}

impl<K> Conjunction<K> {
    pub fn terms(&self) -> &[Term<K>] {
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

impl<K: Ord + Clone> Conjunction<K> {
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
    /// multi-valued fields, `tag ∈ {a} ∧ tag ∈ {b}` is satisfied by
    /// `{a, b}`, and `age > 20 ∧ age < 30` by `{10, 40}`.
    ///
    #[tracing::instrument(level = "trace", skip_all)]
    pub fn simplify<'a>(
        terms: impl IntoIterator<Item = &'a Term<K>>,
    ) -> Option<Conjunction<K>>
    where
        K: 'a,
    {
        let (negative, positive): (Vec<&Term<K>>, Vec<&Term<K>>) =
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
            .map(|t| without(t, excluded_for(&t.key)))
            .collect::<Option<Vec<_>>>()?;

        let mut out = drop_implied(positive);
        out.extend(excluded);
        out.sort();
        Some(Conjunction { terms: out })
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
fn subtract(ranges: &[Interval], excluded: &Term<impl Sized>) -> Vec<Interval> {
    let points = excluded.values.iter().filter_map(|v| match v {
        Value::Integer(i) => Some(Interval::closed(*i, *i)),
        Value::String(_) | Value::Boolean(_) | Value::Decimal(_) => None,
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
                out.push(Interval::closed(from, c.lo - 1));
            }
            lo = c.hi.checked_add(1).map(|next| next.max(from));
        }
        if let Some(from) = lo.filter(|&from| from <= r.hi) {
            out.push(Interval::closed(from, r.hi));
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
fn merge_exclusions<K: Ord + Clone>(
    mut negative: Vec<&Term<K>>,
) -> Vec<Term<K>> {
    negative.sort_by(|a, b| a.key.cmp(&b.key));
    negative
        .chunk_by(|a, b| a.key == b.key)
        .map(|same_key| {
            let values = same_key.iter().flat_map(|t| &t.values).cloned();
            let ranges = same_key.iter().flat_map(|t| &t.ranges).copied();
            let (values, ranges) =
                canonical(values.collect(), ranges.collect());
            Term {
                key: same_key[0].key.clone(),
                negated: true,
                values,
                ranges,
            }
        })
        .filter(|t| !t.values.is_empty() || !t.ranges.is_empty())
        .collect()
}

/// `t`'s set minus `excluded`'s, in canonical form, or `None` if nothing
/// is left. With `excluded = {4}`:
///
/// ```text
/// age ∈ {5, 3, 4, 3}  →  Some(age ∈ {3, 5})
/// age ∈ {4}           →  None
/// age ∈ [1, 9]        →  Some(age ∈ [1, 3] ∪ [5, 9])
/// ```
fn without<K: Clone>(
    t: &Term<K>,
    excluded: Option<&Term<K>>,
) -> Option<Term<K>> {
    let (values, ranges) = match excluded {
        None => (t.values.clone(), t.ranges.clone()),
        Some(e) => (
            t.values
                .iter()
                .filter(|v| !e.contains(v.as_ref()))
                .cloned()
                .collect(),
            subtract(&t.ranges, e),
        ),
    };
    let (values, ranges) = canonical(values, ranges);
    (!values.is_empty() || !ranges.is_empty()).then(|| Term {
        key: t.key.clone(),
        negated: false,
        values,
        ranges,
    })
}

/// How many members `t`'s set has. A subset never has more, so sorting by
/// this puts each set before any it's a strict subset of.
fn count<K>(t: &Term<K>) -> u128 {
    t.values.len() as u128 + t.ranges.iter().map(|r| r.len()).sum::<u128>()
}

/// Whether every member of `a`'s set is in `b`'s. A range of `a` counts
/// only if one range of `b` holds it all, so this can miss a subset that
/// `b` covers piecewise, which only leaves a term in place.
fn is_subset<K>(a: &Term<K>, b: &Term<K>) -> bool {
    a.values.iter().all(|v| b.contains(v.as_ref()))
        && a.ranges
            .iter()
            .all(|r| b.ranges.iter().any(|s| s.lo <= r.lo && r.hi <= s.hi))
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
fn drop_implied<K: Ord>(mut terms: Vec<Term<K>>) -> Vec<Term<K>> {
    terms.sort_by(|a, b| (&a.key, count(a)).cmp(&(&b.key, count(b))));
    let mut kept: Vec<Term<K>> = Vec::with_capacity(terms.len());
    for t in terms {
        let implied = kept.iter().any(|k| k.key == t.key && is_subset(k, &t));
        if !implied {
            kept.push(t);
        }
    }
    kept
}

/// Terms joined by `∧`; an empty conjunction prints as `true`.
impl<K: fmt::Display> fmt::Display for Conjunction<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.terms.is_empty() {
            return f.write_str("true");
        }
        let terms: Vec<String> =
            self.terms.iter().map(ToString::to_string).collect();
        f.write_str(&terms.join(" ∧ "))
    }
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
        term.ranges = ranges.iter().map(|&(lo, hi)| iv(lo, hi)).collect();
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
            let bound =
                op.clone().interval(v).and_then(|r| r.bind(Type::Integer));
            assert_eq!(bound, want.map(|(lo, hi)| iv(lo, hi)), "{op:?} {v}");
        }
    }

    /// On a decimal field an integer end scales to the field's units, an
    /// open one to just past its integer; an infinite one stays infinite,
    /// and one past what the field can hold is cut or leaves nothing.
    #[test]
    fn an_integer_range_binds_to_the_fields_units() {
        let at = |scale, op: Comparison, v| {
            op.interval(v).and_then(|r| r.bind(Type::Decimal { scale }))
        };
        assert_eq!(at(2, Comparison::Gt, 9), Some(iv(901, i64::MAX)));
        assert_eq!(at(1, Comparison::Lt, 9), Some(iv(i64::MIN, 89)));
        let on_decimals = |op, v| at(6, op, v);
        assert_eq!(
            on_decimals(Comparison::Gt, 9),
            Some(iv(9_000_001, i64::MAX))
        );
        assert_eq!(
            on_decimals(Comparison::Ge, 9),
            Some(iv(9_000_000, i64::MAX))
        );
        assert_eq!(
            on_decimals(Comparison::Lt, -1),
            Some(iv(i64::MIN, -1_000_001))
        );
        assert_eq!(
            on_decimals(Comparison::Le, -1),
            Some(iv(i64::MIN, -1_000_000))
        );
        // Past ±9.2 × 10¹²: everything, or nothing.
        let huge = 10_i64.pow(13);
        assert_eq!(
            on_decimals(Comparison::Lt, huge),
            Some(iv(i64::MIN, i64::MAX))
        );
        assert_eq!(on_decimals(Comparison::Gt, huge), None);
    }

    /// A decimal bound rounds inward to the field's scale: a closed end to
    /// the nearest unit inside it, an open one past it.
    #[test]
    fn a_decimal_range_rounds_inward_to_the_fields_scale() {
        let at = |scale, op: Comparison, text| {
            let d = Decimal::parse(text).unwrap();
            op.decimal_interval(d).bind(Type::Decimal { scale })
        };
        assert_eq!(at(2, Comparison::Gt, "9.5"), Some(iv(951, i64::MAX)));
        assert_eq!(at(1, Comparison::Gt, "9.55"), Some(iv(96, i64::MAX)));
        assert_eq!(at(1, Comparison::Ge, "9.55"), Some(iv(96, i64::MAX)));
        assert_eq!(at(1, Comparison::Ge, "9.50"), Some(iv(95, i64::MAX)));
        assert_eq!(at(1, Comparison::Lt, "9.55"), Some(iv(i64::MIN, 95)));
        assert_eq!(at(1, Comparison::Lt, "9.50"), Some(iv(i64::MIN, 94)));
        assert_eq!(at(1, Comparison::Le, "-9.55"), Some(iv(i64::MIN, -96)));
        assert_eq!(at(4, Comparison::Lt, "0.5"), Some(iv(i64::MIN, 4999)));
        let between = |scale, lo: &str, hi: &str| {
            let (lo, hi) =
                (Decimal::parse(lo).unwrap(), Decimal::parse(hi).unwrap());
            Interval::decimal(lo.digits(), hi.digits(), lo.places())
                .and_then(|r| r.bind(Type::Decimal { scale }))
        };
        // Nothing of scale 1 is in [9.51, 9.59].
        assert_eq!(between(1, "9.51", "9.59"), None);
        assert_eq!(between(2, "9.51", "9.59"), Some(iv(951, 959)));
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
            subtract(&[iv(21, 29)], &set(&[25], &[(28, 40)])),
            [iv(21, 24), iv(26, 27)]
        );
        assert_eq!(
            subtract(&[iv(0, i64::MAX)], &set(&[i64::MAX], &[(10, 20)])),
            [iv(0, 9), iv(21, i64::MAX - 1)]
        );
        assert_eq!(subtract(&[iv(1, 9)], &set(&[], &[(0, i64::MAX)])), []);
    }

    #[test]
    fn without_reduces_a_range_to_values() {
        let t = set(&[], &[(1, 3)]);
        assert_eq!(without(&t, Some(&set(&[2], &[]))), Some(set(&[1, 3], &[])));
        assert_eq!(without(&t, Some(&set(&[], &[(0, 5)]))), None);
    }

    #[test]
    fn subset_requires_one_range_to_hold_a_range() {
        assert!(is_subset(&set(&[4], &[(5, 6)]), &set(&[], &[(1, 9)])));
        assert!(!is_subset(&set(&[], &[(1, 9)]), &set(&[], &[(1, 8)])));
        // Covered piecewise, so missed: the term just stays.
        assert!(!is_subset(&set(&[], &[(1, 3)]), &set(&[1, 2, 3], &[])));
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

    #[test]
    fn term_type_includes_ranges() {
        assert_eq!(set(&[], &[(1, 2)]).ty(), Ok(Some(Type::Integer)));
        let mut mixed = Term::is_in("age", vec![Value::from("x")]);
        mixed.ranges.push(iv(1, 2));
        assert!(mixed.ty().is_err());
    }
}
