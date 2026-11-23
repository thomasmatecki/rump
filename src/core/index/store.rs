//! Where an index keeps its posting lists: how a conjunction's terms post
//! into them, and how a query's assignment finds them. The matcher in
//! [`query`](super::query) only reads what a store hands it.
//!
//! Two stores: [`DocumentStore`] for terms testing a field's values, and
//! [`AtomStore`] for propositional atoms, `x` and `¬x`.

use super::posting::{
    ConjunctionId, PostingEntry, PostingKey, PostingKeyRef, PostingList,
    push_at,
};
use super::query::KeyPostings;
use super::{Key, Ordinal, range};
use crate::core::assignment::KeyValue;
use crate::core::term::{Conjunction, Interval, Predicate, Set};
use crate::core::value::ValueRef;

/// The posting lists of a [`ConjunctionIndex`](super::ConjunctionIndex),
/// written by `post` and read by `push_postings`, which must find a term's
/// lists from any assignment item the term holds for. The index keeps what
/// describes conjunctions rather than terms: sizes, ids and `zero`.
///
/// Only this crate can implement it, since only it can build a
/// [`KeyPostings`].
pub trait PostingStore: Default {
    /// What terms are on, and the matcher groups lines by.
    type Key: Key;
    /// What terms apply to their keys: the `P` of the conjunctions the
    /// store posts.
    type Predicate: Predicate;
    /// One item of an assignment, e.g. a key-value pair.
    type Item<'q>;
    /// What the matcher groups an assignment's lists by, one match line per
    /// group, since `k` counts terms met, not items: a key and an ordinal
    /// for documents, an atom for atoms.
    type Group<'a>: Ord + Copy
    where
        Self: 'a;

    /// Posts each term of `conjunction`, as `id`, to bucket `size` (`k`)
    /// of its lists.
    fn post(
        &mut self,
        id: ConjunctionId,
        size: usize,
        conjunction: &Conjunction<Self::Key, Self::Predicate>,
    );

    /// Pushes the lists `item` reaches to `out`, at most one
    /// [`KeyPostings`] per group. A group borrows only the store, so the
    /// result outlives `item`.
    fn push_postings<'a>(
        &'a self,
        item: &Self::Item<'_>,
        out: &mut Vec<KeyPostings<'a, Self::Group<'a>>>,
    );
}

/// Posting lists for terms on document fields: each `(key, ordinal, shift,
/// value)` maps to its lists by size, as the table on
/// [`ConjunctionIndex`](super::ConjunctionIndex) shows. An assignment is
/// key-value pairs.
pub struct DocumentStore<K> {
    /// Each posting key's lists, by conjunction size. A query looks each of
    /// its key-values up at every ordinal to `max_ordinal`, by a borrowed
    /// [`PostingKeyRef`], then reaches each size bucket by indexing. A
    /// [`MatchList`](super::match_list::MatchList) borrows these lists, so
    /// queries copy nothing.
    pub(super) index: hashbrown::HashMap<
        PostingKey<K>,
        Vec<PostingList>,
        foldhash::fast::RandomState,
    >,
    /// The largest ordinal posted: 0 unless a conjunction repeats a key.
    /// A query looks each key-value up once per ordinal to this, so a
    /// conjunction with many `∈` terms on one key slows every query.
    pub(super) max_ordinal: Ordinal,
    /// For each key a range has posted blocks on, a bit mask of the shifts
    /// a query must check for that key: bit `s - 1` is set if some block on
    /// the key is at shift `s` (1 to 64). Shift 0, the exact value, has no
    /// bit: a query always checks it. A query looks an integer value up at
    /// each set bit's shift, as well as exactly.
    ///
    /// With blocks on `age` at shifts 4 and 8 (blocks of 16 and 256):
    ///
    /// ```text
    /// shifts[age] = 1000_1000      bits 3 and 7: shifts 4 and 8
    /// ```
    ///
    /// Bits are only ever set, never cleared. Empty unless some term has a
    /// range, so an index without ranges never consults it.
    pub(super) shifts: hashbrown::HashMap<K, u64, foldhash::fast::RandomState>,
}

impl<K: Key> DocumentStore<K> {
    /// Posts `range` as the blocks that tile it (see [`range::blocks`]),
    /// each to bucket `size` like a value, and sets the bits of their
    /// shifts in `key`'s mask.
    fn post_range(
        &mut self,
        key: &K,
        ordinal: Ordinal,
        range: Interval,
        size: usize,
        entry: PostingEntry,
    ) {
        for block in range::blocks(range) {
            let value = ValueRef::Integer(block.value);
            self.post_at(key, ordinal, block.shift, value, size, entry);
            if block.shift > 0 {
                self.add_shift(key, block.shift);
            }
        }
    }

    /// Pushes `entry` to bucket `size` of the posting key `(key, ordinal,
    /// shift, value)`.
    fn post_at(
        &mut self,
        key: &K,
        ordinal: Ordinal,
        shift: u8,
        value: ValueRef<'_>,
        size: usize,
        entry: PostingEntry,
    ) {
        let probe = PostingKeyRef {
            key,
            ordinal,
            shift,
            value,
        };
        // Look up by reference first: most posting keys already have
        // lists, so only a new one pays for a `PostingKey`.
        let buckets = match self.index.get_mut(&probe) {
            Some(buckets) => buckets,
            None => self.index.entry(probe.to_owned()).or_default(),
        };
        // Bucket `k` of this posting key.
        push_at(buckets, size, entry);
    }

    /// Sets `shift`'s bit (1 to 64) in `key`'s mask in `shifts`, so queries
    /// look its values up at that shift.
    fn add_shift(&mut self, key: &K, shift: u8) {
        let bit = 1 << (shift - 1);
        match self.shifts.get_mut(key) {
            Some(mask) => *mask |= bit,
            None => {
                self.shifts.insert(key.clone(), bit);
            }
        }
    }

    /// Pushes the lists of `(key, ordinal, shift, value)` to `out`, if the
    /// index has that posting key.
    #[inline]
    fn push_posting<'a>(
        &'a self,
        key: &K,
        ordinal: Ordinal,
        shift: u8,
        value: ValueRef<'_>,
        out: &mut Vec<KeyPostings<'a, (&'a K, Ordinal)>>,
    ) {
        let probe = PostingKeyRef {
            key,
            ordinal,
            shift,
            value,
        };
        if let Some((posting_key, buckets)) = self.index.get_key_value(&probe) {
            out.push(KeyPostings {
                group: (&posting_key.key, ordinal),
                buckets,
            });
        }
    }
}

impl<K: Key> PostingStore for DocumentStore<K> {
    type Key = K;
    type Predicate = Set;
    type Item<'q> = KeyValue<'q, K>;
    /// An `∈` term on a key and its ordinal, with the `∉` term at ordinal 0.
    type Group<'a>
        = (&'a K, Ordinal)
    where
        K: 'a;

    /// Posts each term once per value, and each range as blocks, under the
    /// term's ordinal among the `∈` terms on its key.
    ///
    /// Panics if a conjunction has more than
    /// [`MAX_TERMS_PER_KEY`](super::MAX_TERMS_PER_KEY) `∈` terms on one key,
    /// which normalization rejects first.
    fn post(
        &mut self,
        id: ConjunctionId,
        size: usize,
        conjunction: &Conjunction<K>,
    ) {
        let terms = conjunction.terms();
        for (i, term) in terms.iter().enumerate() {
            // Terms are sorted by key, then `∈` before `∉`, so the `∈` terms
            // just before this one on its key are its earlier siblings. A
            // `∉` term posts with the first.
            let ordinal = if term.negated {
                0
            } else {
                terms[..i]
                    .iter()
                    .rev()
                    .take_while(|t| t.key == term.key)
                    .count()
            };
            let ordinal = Ordinal::try_from(ordinal)
                .expect("more than MAX_TERMS_PER_KEY `∈` terms on one key");
            self.max_ordinal = self.max_ordinal.max(ordinal);
            let entry = PostingEntry::new(id, term.negated);
            for value in &term.predicate.values {
                self.post_at(
                    &term.key,
                    ordinal,
                    0,
                    value.as_ref(),
                    size,
                    entry,
                );
            }
            for &range in &term.predicate.ranges {
                self.post_range(&term.key, ordinal, range, size, entry);
            }
        }
    }

    /// One [`KeyPostings`] per ordinal posted under `kv`: none if nothing
    /// is. The reading half of [`post`](Self::post): the two build posting
    /// keys the same way.
    ///
    /// A loop that pushes, not an iterator `out` extends from: a
    /// `filter_map` that `KeyGroups::new` extended from added instructions
    /// to every lookup (#46: up to +2.9% on `match_iter`).
    fn push_postings<'a>(
        &'a self,
        kv: &KeyValue<'_, K>,
        out: &mut Vec<KeyPostings<'a, (&'a K, Ordinal)>>,
    ) {
        // The bit mask of shifts this key has range blocks at, if `kv`'s
        // value is an integer: one more lookup per set bit, per ordinal.
        let blocks = match kv.value {
            ValueRef::Integer(v) if !self.shifts.is_empty() => {
                self.shifts.get(&kv.key).map(|&mask| (v, mask))
            }
            _ => None,
        };
        // An ordinal can be missing below one that isn't: `tag ∈ {a} ∧
        // tag ∈ {b}` posts `b` only at 1. So try each.
        for ordinal in 0..=self.max_ordinal {
            self.push_posting(&kv.key, ordinal, 0, kv.value, out);
            if let Some((v, mut mask)) = blocks {
                // Each set bit, lowest first: its position is `shift - 1`,
                // and `mask & (mask - 1)` clears it.
                while mask != 0 {
                    let shift = mask.trailing_zeros() as u8 + 1;
                    mask &= mask - 1;
                    let value = ValueRef::Integer(range::block_of(v, shift));
                    self.push_posting(&kv.key, ordinal, shift, value, out);
                }
            }
        }
    }
}

// By hand: deriving would require `K: Default`.
impl<K> Default for DocumentStore<K> {
    fn default() -> Self {
        Self {
            index: hashbrown::HashMap::default(),
            max_ordinal: 0,
            shifts: hashbrown::HashMap::default(),
        }
    }
}

/// Posting lists for propositional atoms (`Term<u32, ()>`), in a row per
/// atom indexed by its id. An assignment is the atoms that are true, each
/// once; the rest are false. `x` posts a positive entry in `x`'s row and
/// `¬x` a negative one, so a true `x` knocks out every conjunction with
/// `¬x`. No hashing, values, ordinals or shifts: a simplified conjunction
/// has at most one term per atom.
///
/// Ids should be dense: posting atom `n` grows the rows to `n + 1`.
#[derive(Default)]
pub struct AtomStore {
    /// Atom `i`'s lists by size, at index `i`.
    rows: Vec<Vec<PostingList>>,
}

impl PostingStore for AtomStore {
    type Key = u32;
    type Predicate = ();
    type Item<'q> = u32;
    type Group<'a> = u32;

    fn post(
        &mut self,
        id: ConjunctionId,
        size: usize,
        conjunction: &Conjunction<u32, ()>,
    ) {
        for term in conjunction.terms() {
            let atom = term.key as usize;
            if self.rows.len() <= atom {
                self.rows.resize_with(atom + 1, Vec::new);
            }
            let entry = PostingEntry::new(id, term.negated);
            push_at(&mut self.rows[atom], size, entry);
        }
    }

    /// `atom`'s row, if a term has posted to it.
    fn push_postings<'a>(
        &'a self,
        &atom: &u32,
        out: &mut Vec<KeyPostings<'a, u32>>,
    ) {
        if let Some(buckets) = self.rows.get(atom as usize)
            && !buckets.is_empty()
        {
            out.push(KeyPostings {
                group: atom,
                buckets,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::core::expr::ast::ExprBuilder;
    use crate::core::expr::normalize::DisjunctiveNormalForm;
    use crate::core::index::ConjunctionIndex;
    use crate::core::term::Term;

    type AtomIndex = ConjunctionIndex<AtomStore>;

    /// `x`, or `¬x` when `negated`.
    fn atom(key: u32, negated: bool) -> Term<u32, ()> {
        Term {
            key,
            negated,
            predicate: (),
        }
    }

    /// Whether every literal holds when exactly `true_atoms` are true.
    fn holds(conjunction: &Conjunction<u32, ()>, true_atoms: &[u32]) -> bool {
        conjunction
            .terms()
            .iter()
            .all(|t| true_atoms.contains(&t.key) != t.negated)
    }

    #[test]
    fn atoms_match_a_cnf_through_its_dnf() {
        // (x1 ∨ ¬x2) ∧ (x2 ∨ x3) ∧ (¬x1 ∨ ¬x3) ∧ (x1 ∨ x2 ∨ x3)
        let cnf: [&[(u32, bool)]; 4] = [
            &[(1, false), (2, true)],
            &[(2, false), (3, false)],
            &[(1, true), (3, true)],
            &[(1, false), (2, false), (3, false)],
        ];
        let mut b = ExprBuilder::<u32, ()>::new();
        for clause in cnf {
            for &(key, negated) in clause {
                b.term(atom(key, negated));
            }
            b.or(clause.len() as u32).unwrap();
        }
        b.and(cnf.len() as u32).unwrap();
        let dnf = DisjunctiveNormalForm::try_from(b.finish().unwrap()).unwrap();
        let mut index = AtomIndex::default();
        for c in dnf {
            index.insert(c);
        }
        let matches = |true_atoms: &[u32]| index.match_iter(true_atoms).count();
        assert_eq!(matches(&[1, 2]), 1);
        assert_eq!(matches(&[3]), 1);
        assert_eq!(matches(&[1]), 0);
        assert_eq!(matches(&[1, 2, 3]), 0);
        assert_eq!(matches(&[]), 0);
    }

    proptest! {
        /// The index returns exactly the conjunctions of literals over
        /// atoms 0 to 4 that a set of true atoms satisfies.
        #[test]
        fn match_iter_agrees_with_evaluation(
            conjunctions in prop::collection::vec(
                prop::collection::vec(
                    (0u32..5, any::<bool>()).prop_map(|(k, n)| atom(k, n)),
                    0..=4,
                ),
                1..=8,
            ),
            true_atoms in prop::collection::btree_set(0u32..6, 0..=5),
        ) {
            let conjunctions: Vec<Conjunction<u32, ()>> = conjunctions
                .iter()
                .filter_map(Conjunction::simplify)
                .collect();
            let mut index = AtomIndex::default();
            for c in &conjunctions {
                index.insert(c.clone());
            }
            let true_atoms: Vec<u32> = true_atoms.into_iter().collect();
            let expected: Vec<ConjunctionId> = conjunctions
                .iter()
                .enumerate()
                .filter(|(_, c)| holds(c, &true_atoms))
                .map(|(id, _)| id)
                .collect();
            let mut found: Vec<_> = index.match_iter(&true_atoms).collect();
            found.sort_unstable();
            prop_assert_eq!(found, expected);
        }
    }
}
