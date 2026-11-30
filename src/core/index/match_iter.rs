//! One query: the iterator that scans the assignment's posting lists, as
//! [`groups`](super::groups) gathers them, one bucket at a time.

use super::groups::KeyGroups;
use super::match_list::MatchList;
use super::posting::ConjunctionId;
use super::{ConjunctionIndex, Key};
use crate::core::assignment::KeyValue;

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
    /// [`ConjunctionIndex`]'s docs: a
    /// [`KeyedPostings`](super::groups::KeyedPostings) per (key, ordinal,
    /// value) the index has, sorted by (key, ordinal), so each group, one
    /// line in every bucket, is a run of neighbours. A `KeyedPostings` keeps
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
