//! One query: the assignment's posting lists, grouped by attribute, and the
//! iterator that scans them one bucket at a time.

use std::borrow::Borrow;
use std::hash::Hash;

use super::match_list::{CursorPool, MatchLine, MatchList};
use super::posting::{ConjunctionId, PostingEntry, PostingList};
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
/// by attribute.
///
/// Each pair has its posting lists, one list for each conjunction size. The
/// index has no postings for the other pairs of the assignment, so they are
/// not in a group.
///
/// The pairs are in key order. Thus, the values of one attribute are next to
/// each other, and [`iter`](Self::iter) finds each group with one scan.
///
/// [`new`](Self::new) makes the groups one time for each query. It does all
/// the hash lookups of the query.
pub(super) struct KeyGroups<'a, K>(Vec<KeyPostings<'a, K>>);

impl<'a, K: Key> KeyGroups<'a, K> {
    /// The keys are borrowed from the index's copy, so the groups live as
    /// long as the index, not the assignment.
    pub(super) fn new<Q>(
        index: &'a ConjunctionIndex<K>,
        assignment: &[KeyValue<'_, Q>],
    ) -> Self
    where
        K: Borrow<Q>,
        Q: Hash + Eq,
    {
        // Sized for every key-value, so dropping unknown ones never grows it,
        // unless repeated terms on a key add more.
        let mut kvs = Vec::with_capacity(assignment.len());
        for kv in assignment {
            index.push_postings(kv, &mut kvs);
        }
        // Stable, so an attribute's values keep their order.
        kvs.sort_by_key(|p| (p.key, p.ordinal));
        Self(kvs)
    }

    /// One slice per (attribute, ordinal): each `∈` term on a key gets its
    /// own line.
    fn iter(&self) -> impl Iterator<Item = &[KeyPostings<'a, K>]> {
        self.0
            .chunk_by(|a, b| (a.key, a.ordinal) == (b.key, b.ordinal))
    }

    /// Number of groups: distinct attributes, counting each `∈` term on a
    /// repeated key.
    pub(super) fn len(&self) -> usize {
        self.iter().count()
    }
}

/// An interator over matching Conjections' Ids. Returned by
/// [`ConjunctionIndex::match_iter`]. Scans the buckets in order, one
/// [`MatchList`] at a time, refilling the same buffers for each.
pub struct MatchIter<'a, K> {
    /// The index being queried. Borrowed for the whole query, so it can't
    /// change until the iterator is dropped. Read for its `zero` list.
    index: &'a ConjunctionIndex<K>,
    /// The assignment's attributes that the index knows, each with its
    /// posting lists by size. Built once in `new`, by the query's only hash
    /// lookups; every bucket reads it again.
    groups: KeyGroups<'a, K>,
    /// The `k` of the bucket `next` starts once `current` runs out.
    next_size: usize,
    /// The last `k` to scan: the smaller of the number of attributes and
    /// the largest `k` in the index. A conjunction needing more attributes
    /// than the assignment has can't match.
    max_size: usize,
    /// At most one line per attribute, plus `zero`. Each bucket reserves
    /// this much for its lines and order, so only the first bucket
    /// allocates them.
    lines_capacity: usize,
    /// Scratch for `push_lines`: one attribute's non-empty lists in the
    /// bucket being built. Reused for every attribute and bucket.
    lists: Vec<&'a [PostingEntry]>,
    /// Spare cursor buffers for `Merged` lines, handed back between
    /// buckets so each attribute with several values allocates its buffer
    /// once per query.
    pool: CursorPool<'a>,
    /// The bucket being scanned. Starts as an empty bucket that yields
    /// nothing, so the first `next` starts bucket 0; each later bucket
    /// reuses its buffers.
    pub(super) current: MatchList<'a>,
}

impl<'a, K: Key> MatchIter<'a, K> {
    /// Does the query's hash lookups; the buckets are scanned lazily.
    pub(super) fn new<Q>(
        index: &'a ConjunctionIndex<K>,
        assignment: &[KeyValue<'_, Q>],
    ) -> Self
    where
        K: Borrow<Q>,
        Q: Hash + Eq,
    {
        let groups = KeyGroups::new(index, assignment);
        let keys = groups.len();
        Self {
            index,
            // The largest `k` this assignment could satisfy.
            max_size: keys.min(index.max_size),
            next_size: 0,
            lines_capacity: keys + 1,
            groups,
            lists: Vec::new(),
            pool: CursorPool::for_keys(keys),
            current: MatchList::new(0, Vec::new()),
        }
    }

    /// Makes `current` scan bucket `size` (`k`), reusing the finished bucket's
    /// buffers. The old `MatchList`'s `v` and `order` are taken out of it
    /// rather than dropped, then emptied and refilled, so a query allocates
    /// them once rather than once per bucket.
    ///
    /// ```text
    /// current: MatchList { j, v: [bucket 2's lines], order: [its slots] }
    ///    │
    ///    │ mem::replace: move it out, leave an empty placeholder
    ///    ▼
    /// done:    MatchList { j, v, order }
    ///    │
    ///    │ into_buffers: take it apart; j is dropped
    ///    ▼
    /// lines: [old lines]    order: [old slots]
    ///    │
    ///    │ recycle, clear: length 0, memory kept;
    ///    │                 Merged lines' cursor Vecs go to the pool
    ///    │ reserve:        allocates only on the first bucket
    ///    │ push_lines:     fill lines for bucket 3
    ///    ▼
    /// lines: [new lines]    order: []
    ///    │
    ///    │ with_buffers: put it back together, fill and sort order
    ///    ▼
    /// current: MatchList { j, v: [bucket 3's lines], order: [its slots] }
    /// ```
    pub(super) fn start_bucket(&mut self, size: usize) {
        let done =
            std::mem::replace(&mut self.current, MatchList::new(0, Vec::new()));
        let (mut lines, mut order) = done.into_buffers();
        // Empty first: `reserve` counts from the current length.
        self.pool.recycle(&mut lines);
        order.clear();
        lines.reserve(self.lines_capacity);
        order.reserve(self.lines_capacity);
        self.push_lines(size, &mut lines);
        self.current = MatchList::with_buffers(size, lines, order);
    }

    /// Pushes the lines for bucket `size` (`k`): one per attribute with a posting
    /// list there, plus `zero` in bucket 0. Every assignment satisfies
    /// `zero`: it counts as the one line a size-0 conjunction needs, and the
    /// assignment's lines can only knock conjunctions out of it with negated
    /// entries.
    ///
    /// `lists` is scratch, reused across buckets, and merged lines take
    /// their cursor buffers from `pool`.
    fn push_lines(&mut self, size: usize, lines: &mut Vec<MatchLine<'a>>) {
        // One match line per attribute, not per (key, value): `k` counts
        // attributes, so several values of one attribute must not satisfy it
        // alone.
        for group in self.groups.iter() {
            self.lists.clear();
            self.lists.extend(
                group
                    .iter()
                    .filter_map(|p| p.buckets.get(size))
                    .filter(|list| !list.is_empty())
                    .map(Vec::as_slice),
            );
            match self.lists.as_slice() {
                [] => {}
                [entries] => lines.push(MatchLine::new(entries)),
                lists => {
                    lines.push(MatchLine::merged_from(lists, &mut self.pool))
                }
            }
        }
        if size == 0 && !self.index.zero.is_empty() {
            lines.push(MatchLine::new(&self.index.zero));
        }
    }
}

impl<K: Key> Iterator for MatchIter<'_, K> {
    type Item = ConjunctionId;

    fn next(&mut self) -> Option<ConjunctionId> {
        loop {
            // Yield from `current` until it runs out.
            if let Some(id) = self.current.next() {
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
