//! One query: the assignment's posting lists, grouped by field, and the
//! iterator that scans them one bucket at a time.

use super::match_list::{Lines, MatchList};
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
    groups: KeyGroups<'a, K>,

    /// The `k` of the bucket `next` starts once `bucket` runs out.
    next_size: usize,
    /// The last `k` to scan: the smaller of the number of fields and
    /// the largest `k` in the index. A conjunction needing more fields
    /// than the assignment has can't match.
    max_size: usize,
    /// At most one line per field, plus `zero`. Each bucket reserves
    /// this much for its order, so only the first bucket allocates it.
    lines_capacity: usize,
    /// At most one cursor per key-value, plus `zero`. Each bucket reserves
    /// this much for its cursors, so only the first bucket allocates them.
    cursors_capacity: usize,
    /// The bucket being scanned. Starts as an empty bucket that yields
    /// nothing, so the first `next` starts bucket 0; each later bucket
    /// reuses its buffers.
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
            lines_capacity: keys + 1,
            cursors_capacity: groups.pairs() + 1,
            groups,
            bucket: MatchList::default(),
        }
    }

    /// Makes bucket's `size` (`k`), reusing the finished bucket's buffers. The
    /// old `MatchList`'s cursors and order are taken out of it rather than
    /// dropped, then emptied and refilled, so a query allocates them once
    /// rather than once per bucket.
    ///
    /// ```text
    /// bucket: MatchList { j, cursors: [bucket 2's], order: [its slots] }
    ///    │
    ///    │ mem::take: move it out, leave an empty MatchList
    ///    │ into_lines: take it apart; j is dropped
    ///    ▼
    /// lines: Lines { cursors: [old], order: [old] }
    ///    │
    ///    │ clear:      length 0, memory kept
    ///    │ reserve:    allocates only on the first bucket
    ///    │ push_lines: a run of cursors and a slot per field, for bucket 3
    ///    ▼
    /// lines: Lines { cursors: [new], order: [unsorted slots] }
    ///    │
    ///    │ MatchList::new: key and sort the slots
    ///    ▼
    /// bucket: MatchList { j, cursors: [bucket 3's], order: [its slots] }
    /// ```
    pub(super) fn start_bucket(&mut self, size: usize) {
        let mut lines = std::mem::take(&mut self.bucket).into_lines();
        // Empty first: `reserve` counts from the current length.
        lines.clear();
        lines.reserve(self.lines_capacity, self.cursors_capacity);
        self.push_lines(size, &mut lines);
        self.bucket = MatchList::new(size, lines);
    }

    /// Pushes the lines for bucket `size` (`k`): one per field with a posting
    /// list there, plus `zero` in bucket 0. Every assignment satisfies
    /// `zero`: it counts as the one line a size-0 conjunction needs, and the
    /// assignment's lines can only knock conjunctions out of it with negated
    /// entries.
    fn push_lines(&self, size: usize, lines: &mut Lines<'a>) {
        // One match line per field, not per (key, value): `k` counts
        // fields, so several values of one field must not satisfy it
        // alone.
        for group in self.groups.iter() {
            let new_lines = group
                .iter()
                .filter_map(|p| p.buckets.get(size))
                .filter(|list| !list.is_empty())
                .map(Vec::as_slice);

            lines.push(new_lines);
        }
        if size == 0 && !self.index.zero.is_empty() {
            lines.push([self.index.zero.as_slice()]);
        }
    }
}

impl<K: Key> Iterator for MatchIter<'_, K> {
    type Item = ConjunctionId;

    fn next(&mut self) -> Option<ConjunctionId> {
        loop {
            // Yield from `current` until it runs out.
            if let Some(id) = self.bucket.next() {
                return Some(id);
            }
            // Past the last bucket: done.
            if self.next_size > self.max_size {
                return None;
            }
            // Start the next bucket. The first call starts bucket 0, since
            // `current` begins empty.
            self.start_bucket(self.next_size);
            // `k += 1`.
            self.next_size += 1;
        }
    }
}
