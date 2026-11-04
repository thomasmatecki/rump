//! Predicates shared by the expression pipeline (which produces them) and
//! the index (which stores them).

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

    // TODO(#1): a conjunction whose terms are all negative has size 0.
    // It is then filed in the `index[0]` bucket, where it can never produce a
    // match line, so it never matches anything. The VLDB paper handles this by
    // giving every size-0 conjunction a synthetic always-true predicate (Z) so
    // that it has one positive posting to match against. See also the
    // `MatchList::new` k=0 TODO and `ConjunctionIndex::match_lists_for`.
    //
    // TODO(#2): this counts positive *terms*, but the query side builds
    // one match line per distinct (key, value) in the assignment. Two positive
    // terms on the same key (`b IN {2} AND b IN {2,3}`) therefore report a size
    // that the query can never reach, and the conjunction never matches. Count
    // distinct positive keys, or reject/merge repeated keys at insert time.
    /// Number of positive terms. This is the `k` bucket the conjunction is
    /// filed under. Negated terms don't count because they can only
    /// disqualify a match.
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
