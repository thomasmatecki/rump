//! One query: the assignment's posting lists, grouped by field, and the
//! iterator that scans them one bucket at a time.

use super::match_list::MatchList;
use super::posting::{ConjunctionId, PostingList};
use super::{ConjunctionIndex, Key, Ordinal};
use crate::core::assignment::KeyValue;

/// One key-value of the assignment that the index contains: its key, the
/// ordinal of the `∈` terms these lists are for, and their posting lists.
pub(super) struct KeyPostings<'a, K> {
    pub(super) key: &'a K,
    pub(super) ordinal: Ordinal,
    /// One posting list per bucket, indexed by conjunction size `k`.
    pub(super) buckets: &'a [PostingList],
}

/// The key-value pairs of an assignment that an index contains, in groups
/// by field.
///
/// Each pair has its posting lists, one list for each conjunction size. The
/// index has no postings for the other pairs of the assignment, so they are
/// not in a group.
///
/// The pairs are in key order. Thus, the values of one field are next to
/// each other, and [`iter`](Self::iter) finds each group with one scan.
///
/// [`new`](Self::new) makes the groups one time for each query. It does all
/// the hash lookups of the query.
pub(super) struct KeyGroups<'a, K>(Vec<KeyPostings<'a, K>>);

impl<'a, K: Key> KeyGroups<'a, K> {
    /// The keys are borrowed from the index's copy, so the groups live as
    /// long as the index, not the assignment.
    pub(super) fn new(
        index: &'a ConjunctionIndex<K>,
        assignment: &[KeyValue<'_, K>],
    ) -> Self {
        // Sized for every key-value, so dropping unknown ones never grows it,
        // unless repeated terms on a key add more.
        let mut kvs = Vec::with_capacity(assignment.len());
        for kv in assignment {
            index.push_postings(kv, &mut kvs);
        }
        // `iter` groups neighbours, so bring each (key, ordinal) together:
        // the assignment's keys come in any order, and `push_postings`
        // interleaves ordinals. Order within a group doesn't matter, since a
        // line takes the smallest entry of its lists.
        kvs.sort_unstable_by_key(|p| (p.key, p.ordinal));
        Self(kvs)
    }

    /// One slice per (field, ordinal): each `∈` term on a key gets its
    /// own line.
    fn iter(&self) -> impl Iterator<Item = &[KeyPostings<'a, K>]> {
        self.0
            .chunk_by(|a, b| (a.key, a.ordinal) == (b.key, b.ordinal))
    }

    /// Number of groups: distinct fields, counting each `∈` term on a
    /// repeated key.
    pub(super) fn len(&self) -> usize {
        self.iter().count()
    }

    /// Number of key-values: at most one posting list each per bucket.
    fn pairs(&self) -> usize {
        self.0.len()
    }
}

/// An interator over matching Conjections' Ids. Returned by
/// [`ConjunctionIndex::match_iter`]. Scans the buckets in order, one
/// [`MatchList`] at a time, refilling the same buffers for each.
pub struct MatchIter<'a, K> {
    /// The index being queried. Borrowed for the whole query, so it can't
    /// change until the iterator is dropped. Read for its `zero` list.
    index: &'a ConjunctionIndex<K>,

    /// The assignment's fields that the index knows, each with its
    /// posting lists by size. Built once in `new`, by the query's only hash
    /// lookups; every bucket reads it again.
    ///
    /// For `{age=3, gender=M, state=CA, tag=b, tag=c}` over the index in
    /// [`ConjunctionIndex`]'s docs: a [`KeyPostings`] per (key, ordinal,
    /// value) the index has, sorted by (key, ordinal), so each group, one
    /// line in every bucket, is a run of neighbours. A `KeyPostings` keeps
    /// only `key`, `ordinal` and `buckets`; the value, in brackets, is what
    /// `push_postings` looked its lists up by, and isn't kept:
    ///
    /// ```text
    ///          key     ordinal  (v)   buckets[0]  buckets[1]  buckets[2]
    /// group 0  age     0        (3)   []          [c0, c3]    [c1, c2]
    /// group 1  gender  0        (M)   []          []          [c2]
    /// group 2  state   0        (CA)  [¬c4]       []          [¬c2]
    /// group 3  tag     0        (b)   []          []          [c5]
    /// group 4  tag     1        (b)   []          []          [c5]
    ///          tag     1        (c)   []          []          [c5]
    /// ```
    ///
    /// - `tag` has two groups, one per ordinal, because `c5` has two `∈`
    ///   terms on it, and each needs a value of its own.
    /// - `tag=c` is posted only at ordinal 1, so it has no `(tag, 0, c)`, and
    ///   a pair the index doesn't have, at any ordinal, isn't here at all.
    /// - [`start_bucket`](Self::start_bucket)`(k)` reads column `k`: group 4
    ///   is one line over two lists in bucket 2, and in bucket 0 only
    ///   group 2 has a list, so its line and `zero`'s are all there are.
    ///   Empty lists are skipped, and a group with none adds no line.
    /// - A range block an integer falls in is one more pair, under its
    ///   shift, in the same group as the integer's own.
    groups: KeyGroups<'a, K>,

    /// The `k` of the bucket `next` starts once `bucket` runs out.
    next_size: usize,
    /// The last `k` to scan: the smaller of the number of fields and
    /// the largest `k` in the index. A conjunction needing more fields
    /// than the assignment has can't match.
    max_size: usize,
    /// The bucket being scanned, refilled in place for each bucket. Starts
    /// empty, so the first `next` starts bucket 0.
    pub(super) bucket: MatchList<'a>,
}

impl<'a, K: Key> MatchIter<'a, K> {
    /// Does the query's hash lookups; the buckets are scanned lazily.
    pub(super) fn new(
        index: &'a ConjunctionIndex<K>,
        assignment: &[KeyValue<'_, K>],
    ) -> Self {
        let groups = KeyGroups::new(index, assignment);
        let keys = groups.len();
        Self {
            index,
            // The largest `k` this assignment could satisfy.
            max_size: keys.min(index.max_size),
            next_size: 0,
            // At most one line per field, and one cursor per key-value,
            // plus `zero`'s: allocated once, here, for every bucket.
            bucket: MatchList::with_capacity(keys + 1, groups.pairs() + 1),
            groups,
        }
    }

    /// Refills `bucket` with the lines for bucket `size` (`k`): one per field
    /// with a posting list there, plus `zero` in bucket 0. Every assignment
    /// satisfies `zero`: it counts as the one line a size-0 conjunction
    /// needs, and the assignment's lines can only knock conjunctions out of
    /// it with negated entries.
    ///
    /// - `size`: the bucket to scan, `k`: the size of the conjunctions in
    ///   it, their number of `∈` terms, and so how many lines a conjunction
    ///   must be on to match (in bucket 0, one: `zero`'s). `0..=max_size`,
    ///   from `next_size`. It indexes each key-value's `buckets`, and
    ///   [`MatchList::clear`] sets the list's `j` from it.
    pub(super) fn start_bucket(&mut self, size: usize) {
        // A different field from `groups`, so both can be borrowed at once.
        let bucket = &mut self.bucket;
        bucket.clear(size);
        // One match line per field, not per (key, value): `k` counts
        // fields, so several values of one field must not satisfy it
        // alone.
        for group in self.groups.iter() {
            bucket.push_line(
                group
                    .iter()
                    .filter_map(|p| p.buckets.get(size))
                    .filter(|list| !list.is_empty())
                    .map(Vec::as_slice),
            );
        }
        if size == 0 && !self.index.zero.is_empty() {
            bucket.push_line([self.index.zero.as_slice()]);
        }
        bucket.sort();
    }
}

impl<K: Key> Iterator for MatchIter<'_, K> {
    type Item = ConjunctionId;

    fn next(&mut self) -> Option<ConjunctionId> {
        loop {
            // Yield from `bucket` until it runs out.
            if let Some(id) = self.bucket.next() {
                return Some(id);
            }
            // Past the last bucket: done.
            if self.next_size > self.max_size {
                return None;
            }
            // Start the next bucket. The first call starts bucket 0, since
            // `bucket` begins empty.
            self.start_bucket(self.next_size);
            // `k += 1`.
            self.next_size += 1;
        }
    }
}
