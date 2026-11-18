//! An inverted index for assignment to conjunction lookup. Based on the DNF
//! algorithm described in: "Indexing Boolean Expressions"; Proc. 35th Int'l
//! Conf. on Very Large Data Bases (PVLDB) (2009), pp. 37-48

pub mod match_list;
pub mod posting;
mod range;

use std::borrow::Borrow;
use std::hash::Hash;

use hashbrown::Equivalent;

use crate::core::assignment::KeyValue;
use crate::core::term::Conjunction;
use crate::core::value::{Value, ValueRef};
use match_list::{CursorPool, MatchLine, MatchList};
use posting::{ConjunctionId, PostingEntry, PostingList};

/// What the index needs of a key: to hash and compare it for lookups, to
/// order a query's pairs into groups, and to copy it into the index. Field
/// names (`String`) are one; any type with these is another.
pub trait Key: Hash + Eq + Ord + Clone {}

impl<T: Hash + Eq + Ord + Clone> Key for T {}

/// An `∈` term's number among the `∈` terms on its key in one conjunction,
/// from 0. Part of every posting key, so it's small: see `PostingKey`.
pub type Ordinal = u16;

/// The most `∈` terms a conjunction may have on one key: one per
/// [`Ordinal`]. Normalization rejects a conjunction with more, before it
/// reaches the index.
pub const MAX_TERMS_PER_KEY: usize = Ordinal::MAX as usize + 1;

/// An inverted index for conjunctions: finds the conjunctions an assignment
/// satisfies. Each key-value pair, with the ordinal of the term it came from
/// among the `∈` terms on its key, maps to its posting lists, one per
/// conjunction size, of conjunction IDs, each flagged as positive (∈) or
/// negated (∉).
///
/// The paper calls this a **k-index**. Each conjunction is filed under its
/// size `k`, its number of `∈` terms, and an assignment satisfies a size-`k`
/// conjunction only if `k` of its attributes (`k` match lines) hit it and
/// none hits a `∉` term. The code calls `k` a *size* and each partition a
/// *bucket*; each place `k` appears is marked `k` in a comment:
///
/// - **Computed** on insert by [`Conjunction::size`].
/// - **Stored** as the index into each posting key's `Vec<PostingList>`
///   (`push_at`), and as `max_size`, the largest `k` inserted.
/// - **Scanned** by [`MatchIter`], which steps `k` from 0 (`next_size`,
///   incremented in `next`) to the smaller of `max_size` and the number of
///   match lines, and builds one [`MatchList`] per `k` (`start_bucket`,
///   `push_lines`).
/// - **Tested** by [`MatchList`], which yields an id that is on at least `k`
///   of its lines (its `j` is `k - 1`). Bucket 0 needs one line, which
///   `zero` provides.
///
/// For example, after inserting these in order:
///
/// ```text
/// c0: age ∈ {3}                                 size 1
/// c1: age ∈ {3} ∧ state ∈ {NY}                  size 2
/// c2: age ∈ {3} ∧ gender ∈ {M} ∧ state ∉ {CA}   size 2
/// c3: age ∈ {3, 4}                              size 1
/// c4: state ∉ {CA, NY}                          size 0
/// c5: tag ∈ {a, b} ∧ tag ∈ {b, c}               size 2
///
/// index: (key, ordinal, value) → posting list by size
/// ┌────────────────┬───────────┬────────────────────┬────────────────────┐
/// │ (key, ord, v)  │ size 0    │ size 1             │ size 2             │
/// ├────────────────┼───────────┼────────────────────┼────────────────────┤
/// │ (age, 0, 3)    │ []        │ [(c0, ∈), (c3, ∈)] │ [(c1, ∈), (c2, ∈)] │
/// │ (age, 0, 4)    │ []        │ [(c3, ∈)]          │                    │
/// │ (gender, 0, M) │ []        │ []                 │ [(c2, ∈)]          │
/// │ (state, 0, CA) │ [(c4, ∉)] │ []                 │ [(c2, ∉)]          │
/// │ (state, 0, NY) │ [(c4, ∉)] │ []                 │ [(c1, ∈)]          │
/// │ (tag, 0, a)    │ []        │ []                 │ [(c5, ∈)]          │
/// │ (tag, 0, b)    │ []        │ []                 │ [(c5, ∈)]          │
/// │ (tag, 1, b)    │ []        │ []                 │ [(c5, ∈)]          │
/// │ (tag, 1, c)    │ []        │ []                 │ [(c5, ∈)]          │
/// └────────────────┴───────────┴────────────────────┴────────────────────┘
/// ```
///
/// The test `conjunction_index_holds_its_doc_example` builds this example
/// and checks the table row for row.
///
/// - A conjunction's size is its number of positive terms. All of its terms,
///   negated ones included, post only into that size's list. That is why
///   `(age, 3)` has separate lists for sizes 1 and 2.
/// - A term posts once per value, so `age ∈ {3, 4}` appears under both.
/// - Lists are in [`ConjunctionId`] order because ids are assigned in
///   insertion order.
/// - A key-value's lists are a `Vec` indexed by size, grown on insert to the
///   largest size it's posted at; sizes it skips hold empty lists.
/// - Size-0 conjunctions are also listed positively in `zero` (`[(c4, ∈)]`
///   here); see the `zero` field.
/// - A conjunction may have several `∈` terms on one key, as c5 does. Each
///   must be met by its own value, so each needs its own match line, but a
///   query would make one line per key. So each term posts under its
///   ordinal among the `∈` terms on its key, from 0, and a query makes one
///   line per (key, ordinal); see `PostingKey`. Every other term here is
///   the only one on its key, so posts at ordinal 0.
/// - The ordinal is part of the key because one value can be posted at
///   several: c5's terms share `b`, so `(tag, 0, b)` and `(tag, 1, b)` are
///   separate lists. `{tag=b}` alone gets lines `(tag, 0)` and `(tag, 1)`,
///   the 2 that size 2 needs, and matches c5, as it should: `b` meets both
///   terms. `{tag=a, tag=c}` matches c5 too, through `(tag, 0, a)` and
///   `(tag, 1, c)`.
/// - A range, from an ordering comparison, posts as a set of values would:
///   it's split into aligned blocks (`range::blocks`), each posted under
///   its shift as well as its ordinal; see `PostingKey`. A query looks an
///   integer up exactly and at each shift its key has blocks at, so
///   `age ∈ [16, 31]` and `age = 25` meet at one posting key. A range term
///   is one `∈` term, so it adds 1 to `k` however many blocks it posts.
pub struct ConjunctionIndex<K> {
    /// Each posting key's lists, by conjunction size. A query looks each of
    /// its key-values up at every ordinal to `max_ordinal`, by a borrowed
    /// [`PostingKeyRef`], then reaches each size bucket by indexing. A
    /// [`MatchList`] borrows these lists, so queries copy nothing.
    index: hashbrown::HashMap<
        PostingKey<K>,
        Vec<PostingList>,
        foldhash::fast::RandomState,
    >,
    /// The largest ordinal posted: 0 unless a conjunction repeats a key.
    /// A query looks each key-value up once per ordinal to this, so a
    /// conjunction with many `∈` terms on one key slows every query.
    max_ordinal: Ordinal,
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
    shifts: hashbrown::HashMap<K, u64, foldhash::fast::RandomState>,
    /// The largest `k` posted, so queries know which buckets exist.
    max_size: usize,
    /// A positive entry for every size-0 conjunction. The paper's synthetic
    /// always-true predicate `Z`, kept out of the key-value space: an
    /// all-negative conjunction has no positive posting of its own, so without
    /// this line an assignment that avoids its exclusions never reaches it.
    zero: PostingList,
    /// How many conjunctions have been inserted, which is the next id. The
    /// conjunctions themselves aren't kept: matching only needs postings.
    inserted: usize,
}

impl<K: Key> ConjunctionIndex<K> {
    pub fn new() -> Self {
        Self {
            index: hashbrown::HashMap::default(),
            max_ordinal: 0,
            shifts: hashbrown::HashMap::default(),
            max_size: 0,
            zero: PostingList::new(),
            inserted: 0,
        }
    }

    /// Ids increase with each insert, so appending keeps every posting list
    /// sorted.
    ///
    /// A [`Conjunction`] is always [simplified](Conjunction::simplify), which
    /// the match algorithm needs: at most one `∉` term per key, no `∈` value
    /// also excluded, and so, with each `∈` term on its own key, at most one
    /// entry per (key, value, conjunction). Posted as is, `c ∉ {2} ∧
    /// c ∈ {2}` would match: `step_off` would advance past its negative entry
    /// onto the positive one in the same line.
    ///
    /// Takes `&mut self`, so it can't run while a query result borrows the
    /// index: drop the result first.
    ///
    /// Panics once ids pass [`PostingEntry::MAX_CONJ_ID`] (about 2.1 billion
    /// conjunctions), the most a packed entry can hold, or if a conjunction
    /// has more than [`MAX_TERMS_PER_KEY`] `∈` terms on one key, which
    /// normalization rejects first.
    pub fn insert(&mut self, conjunction: Conjunction<K>) -> ConjunctionId {
        let id = self.inserted;
        self.inserted += 1;
        self.post(id, &conjunction);
        id
    }

    /// Adds `conjunction`'s entries to the posting lists of its size bucket,
    /// and to `zero` if it has no positive terms.
    fn post(&mut self, id: ConjunctionId, conjunction: &Conjunction<K>) {
        // `k`: the bucket every term of this conjunction posts into.
        let size = conjunction.size();

        if size == 0 {
            self.zero.push(PostingEntry::new(id, false));
        }
        self.max_size = self.max_size.max(size);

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
            for value in &term.values {
                self.post_at(
                    &term.key,
                    ordinal,
                    0,
                    value.as_ref(),
                    size,
                    entry,
                );
            }
            for &range in &term.ranges {
                for block in range::blocks(range) {
                    let value = ValueRef::Integer(block.value);
                    self.post_at(
                        &term.key,
                        ordinal,
                        block.shift,
                        value,
                        size,
                        entry,
                    );
                    if block.shift > 0 {
                        self.add_shift(&term.key, block.shift);
                    }
                }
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
        let by_size = match self.index.get_mut(&probe) {
            Some(by_size) => by_size,
            None => self
                .index
                .entry(PostingKey {
                    key: key.clone(),
                    ordinal,
                    shift,
                    value: value.to_owned(),
                })
                .or_default(),
        };
        // Bucket `k` of this posting key.
        push_at(by_size, size, entry);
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

    /// Pushes `kv`'s posting lists to `out`, one [`KeyPostings`] per
    /// ordinal posted under it: none if nothing is. The key is the index's
    /// copy, so the result outlives `kv`. The reading half of
    /// [`post`](Self::post): the two build posting keys the same way.
    ///
    /// A loop that pushes, not an iterator `out` extends from: a
    /// `filter_map` that `KeyGroups::new` extended from added instructions
    /// to every lookup (#46: up to +2.9% on `match_iter`).
    fn push_postings<'a, Q>(
        &'a self,
        kv: &KeyValue<'_, Q>,
        out: &mut Vec<KeyPostings<'a, K>>,
    ) where
        K: Borrow<Q>,
        Q: Hash + Eq,
    {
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

    /// Pushes the lists of `(key, ordinal, shift, value)` to `out`, if the
    /// index has that posting key.
    #[inline]
    fn push_posting<'a, Q>(
        &'a self,
        key: &Q,
        ordinal: Ordinal,
        shift: u8,
        value: ValueRef<'_>,
        out: &mut Vec<KeyPostings<'a, K>>,
    ) where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let probe = PostingKeyRef {
            key,
            ordinal,
            shift,
            value,
        };
        if let Some((posting_key, by_size)) = self.index.get_key_value(&probe) {
            out.push(KeyPostings {
                key: &posting_key.key,
                ordinal,
                by_size,
            });
        }
    }

    /// Scans only buckets `k` in `0..=min(match lines, largest k)`. A
    /// conjunction that needs more attributes than the assignment has can't
    /// match.
    ///
    /// Takes key-values whose keys `K` borrows as: `FieldId`s for a
    /// `FieldId` index, as a space resolves a `MATCH`. The result borrows
    /// only the index, not the assignment.
    pub fn match_iter<Q>(
        &self,
        assignment: &[KeyValue<'_, Q>],
    ) -> MatchIter<'_, K>
    where
        K: Borrow<Q>,
        Q: Hash + Eq,
    {
        MatchIter::new(self, assignment)
    }
}

impl<K: Key> Default for ConjunctionIndex<K> {
    fn default() -> Self {
        Self::new()
    }
}

/// The key of a posting list: a key-value, the ordinal of the `∈` terms
/// posted under it among those on their key, from 0, and the shift of a
/// range's block. `∉` terms post at ordinal 0; values post at shift 0.
///
/// `tag ∈ {a, b} ∧ tag ∈ {b, c}` posts its first term under `(tag, 0, a)`
/// and `(tag, 0, b)`, and its second under `(tag, 1, b)` and `(tag, 1, c)`.
/// A query matching `tag=b` gets a line from each, as the conjunction's
/// size, 2, requires.
///
/// A range posts each of its blocks (see [`range::blocks`]) as a value: at
/// shift 0 the integer itself, the same key as `field = v`, and above it the
/// block's prefix, so `age ∈ [16, 31]` is `(age, 0, 4, prefix of 16)`.
///
/// The ordinal is part of the key, not an index into the entry, so an entry
/// stays small (56 B with a [`FieldId`](crate::core::schema::FieldId) key)
/// and the common case, a key no conjunction repeats, takes one lookup. The
/// ordinal is a `u16` so the shift fits beside a `FieldId` key without
/// growing the key past 32 bytes.
///
/// Hashes as its [`PostingKeyRef`]: the fields hash in the same order, the key
/// as whatever it borrows as (`Borrow`'s contract), and a [`Value`] as its
/// [`ValueRef`].
#[derive(Debug, PartialEq, Eq, Hash)]
struct PostingKey<K> {
    key: K,
    ordinal: Ordinal,
    shift: u8,
    value: Value,
}

const _: () = assert!(size_of::<PostingKey<u32>>() == 32);

/// A borrowed [`PostingKey`], to look one up without copying its key or
/// value. Its key is any `Q` the index's key borrows as (`String` as `str`).
#[derive(Hash)]
struct PostingKeyRef<'a, Q: ?Sized> {
    key: &'a Q,
    ordinal: Ordinal,
    shift: u8,
    value: ValueRef<'a>,
}

impl<K: Borrow<Q>, Q: ?Sized + Eq> Equivalent<PostingKey<K>>
    for PostingKeyRef<'_, Q>
{
    fn equivalent(&self, owned: &PostingKey<K>) -> bool {
        self.key == owned.key.borrow()
            && self.ordinal == owned.ordinal
            && self.shift == owned.shift
            && self.value == owned.value.as_ref()
    }
}

/// One key-value of the assignment that the index contains: its key, the
/// ordinal of the `∈` terms these lists are for, and their posting lists by
/// conjunction size.
struct KeyPostings<'a, K> {
    key: &'a K,
    ordinal: Ordinal,
    by_size: &'a [PostingList],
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
struct KeyGroups<'a, K>(Vec<KeyPostings<'a, K>>);

impl<'a, K: Key> KeyGroups<'a, K> {
    /// The keys are borrowed from the index's copy, so the groups live as
    /// long as the index, not the assignment.
    fn new<Q>(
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
    fn len(&self) -> usize {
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
    current: MatchList<'a>,
}

impl<'a, K: Key> MatchIter<'a, K> {
    /// Does the query's hash lookups; the buckets are scanned lazily.
    fn new<Q>(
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
    fn start_bucket(&mut self, size: usize) {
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
                    .filter_map(|p| p.by_size.get(size))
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

/// Appends `entry` to the size-`size` list of `by_size`, bucket `k`, growing
/// it with empty lists for the sizes in between.
fn push_at(by_size: &mut Vec<PostingList>, size: usize, entry: PostingEntry) {
    if by_size.len() <= size {
        by_size.resize_with(size + 1, PostingList::new);
    }
    by_size[size].push(entry);
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::core::term::Term;
    use crate::core::value::ValueRef;

    use test_case::test_case;

    /// A `MATCH` pair for an index keyed by field names.
    fn kv<'a>(
        key: &str,
        value: impl Into<ValueRef<'a>>,
    ) -> KeyValue<'a, String> {
        KeyValue::new(key.to_string(), value)
    }

    impl ConjunctionIndex<String> {
        /// A [`MatchList`] over the size-`size` bucket for `assignment`, to
        /// check one bucket; queries scan every bucket through `match_iter`.
        fn match_lists_for(
            &self,
            assignment: &[KeyValue<'_, String>],
            size: usize,
        ) -> MatchList<'_> {
            let mut iter = MatchIter::new(self, assignment);
            iter.start_bucket(size);
            iter.current
        }

        /// How many (key-value, size) posting lists the index holds, empty
        /// ones included. Used to assert that queries do not mutate the
        /// index. See #3.
        fn posting_list_count(&self) -> usize {
            self.index.values().map(Vec::len).sum()
        }
    }

    /// The simplified conjunction of `terms`, which must be satisfiable.
    fn conj(terms: Vec<Term>) -> Conjunction {
        Conjunction::simplify(&terms).expect("satisfiable")
    }

    /// age ∈ {3}
    fn c0() -> Vec<Term> {
        vec![Term::is_in("age", vec![Value::Integer(3)])]
    }

    /// age ∈ {3} ∧ state ∈ {NY}
    fn c1() -> Vec<Term> {
        vec![
            Term::is_in("age", vec![Value::Integer(3)]),
            Term::is_in("state", vec![Value::from("NY")]),
        ]
    }

    /// age ∈ {3} ∧ gender ∈ {F}
    fn c2() -> Vec<Term> {
        vec![
            Term::is_in("age", vec![Value::Integer(3)]),
            Term::is_in("gender", vec![Value::from("F")]),
        ]
    }

    /// age ∈ {3} ∧ gender ∈ {M} ∧ state ∉ {CA}
    fn c3() -> Vec<Term> {
        vec![
            Term::is_in("age", vec![Value::Integer(3)]),
            Term::is_in("gender", vec![Value::from("M")]),
            Term::not_in("state", vec![Value::from("CA")]),
        ]
    }

    /// state ∈ {CA} ∧ gender ∈ {M}
    fn c4() -> Vec<Term> {
        vec![
            Term::is_in("state", vec![Value::from("CA")]),
            Term::is_in("gender", vec![Value::from("M")]),
        ]
    }

    /// age ∈ {3, 4}
    fn c5() -> Vec<Term> {
        vec![Term::is_in(
            "age",
            vec![Value::Integer(3), Value::Integer(4)],
        )]
    }

    /// state ∉ {CA, NY}
    fn c6() -> Vec<Term> {
        vec![Term::not_in(
            "state",
            vec![Value::from("CA"), Value::from("NY")],
        )]
    }

    /// The example in [`ConjunctionIndex`]'s doc comment, c0 to c5,
    /// inserted in order.
    fn doc_example() -> ConjunctionIndex<String> {
        let i = Value::Integer;
        let s = |v: &str| Value::from(v);
        let mut index = ConjunctionIndex::new();
        for terms in [
            vec![Term::is_in("age", vec![i(3)])],
            vec![
                Term::is_in("age", vec![i(3)]),
                Term::is_in("state", vec![s("NY")]),
            ],
            vec![
                Term::is_in("age", vec![i(3)]),
                Term::is_in("gender", vec![s("M")]),
                Term::not_in("state", vec![s("CA")]),
            ],
            vec![Term::is_in("age", vec![i(3), i(4)])],
            vec![Term::not_in("state", vec![s("CA"), s("NY")])],
            vec![
                Term::is_in("tag", vec![s("a"), s("b")]),
                Term::is_in("tag", vec![s("b"), s("c")]),
            ],
        ] {
            index.insert(conj(terms));
        }
        index
    }

    /// The example in [`ConjunctionIndex`]'s doc comment, row for row, so
    /// the table can't drift from the code.
    #[test]
    fn conjunction_index_holds_its_doc_example() {
        let i = Value::Integer;
        let s = |v: &str| Value::from(v);
        let index = doc_example();

        // Each posting key's lists by size, as (id, negated) pairs.
        let mut rows: Vec<_> = index
            .index
            .iter()
            .map(|(key, by_size)| {
                let by_size: Vec<Vec<_>> = by_size
                    .iter()
                    .map(|list| {
                        list.iter()
                            .map(|e| (e.conj_id(), e.is_negated()))
                            .collect()
                    })
                    .collect();
                ((key.key.as_str(), key.ordinal, key.value.clone()), by_size)
            })
            .collect();
        rows.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

        let (yes, no) = (false, true);
        let c5 = vec![vec![], vec![], vec![(5, yes)]];
        assert_eq!(
            rows,
            vec![
                (
                    ("age", 0, i(3)),
                    vec![
                        vec![],
                        vec![(0, yes), (3, yes)],
                        vec![(1, yes), (2, yes)]
                    ]
                ),
                (("age", 0, i(4)), vec![vec![], vec![(3, yes)]]),
                (("gender", 0, s("M")), vec![vec![], vec![], vec![(2, yes)]]),
                (
                    ("state", 0, s("CA")),
                    vec![vec![(4, no)], vec![], vec![(2, no)]]
                ),
                (
                    ("state", 0, s("NY")),
                    vec![vec![(4, no)], vec![], vec![(1, yes)]]
                ),
                (("tag", 0, s("a")), c5.clone()),
                (("tag", 0, s("b")), c5.clone()),
                (("tag", 1, s("b")), c5.clone()),
                (("tag", 1, s("c")), c5),
            ]
        );
        assert_eq!(index.zero, vec![PostingEntry::new(4, false)]);
        assert_eq!((index.max_size, index.max_ordinal), (2, 1));
    }

    /// The query the wiki's K-INDEX-WALKTHROUGH page traces step by step
    /// over the doc example: each bucket's lines and what it yields.
    #[test]
    fn conjunction_index_doc_example_walkthrough() {
        let index = doc_example();
        let assignment = [
            kv("age", 3),
            kv("gender", "M"),
            kv("state", "CA"),
            kv("tag", "b"),
            kv("tag", "c"),
        ];

        // (age, 0), (gender, 0), (state, 0), (tag, 0) and (tag, 1): five
        // lines, so buckets up to min(5, max_size = 2) are scanned.
        assert_eq!(KeyGroups::new(&index, &assignment).len(), 5);
        let bucket = |k| {
            let list = index.match_lists_for(&assignment, k);
            (list.size(), list.collect::<Vec<_>>())
        };
        // Bucket 0: (state, 0) and `zero`; `state ∉ {CA, NY}` rejects c4.
        assert_eq!(bucket(0), (2, vec![]));
        // Bucket 1: (age, 0) alone.
        assert_eq!(bucket(1), (1, vec![0, 3]));
        // Bucket 2: c1 is on one line, c2 is rejected by `state ∉ {CA}`,
        // and c5 is on both of tag's lines.
        assert_eq!(bucket(2), (5, vec![5]));
        assert_eq!(
            index.match_iter(&assignment).collect::<Vec<_>>(),
            [0, 3, 5]
        );
    }

    #[test_case(0, 0 ; "no match k=0")]
    #[test_case(1, 1 ; "match k=1")]
    #[test_case(2, 0 ; "no match k=2")]
    fn conjunction_index_match_list_one_term_assignment(
        k: usize,
        expected: usize,
    ) {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(conj(c0()));

        let assignment = vec![kv("age", 3)];

        let match_list = inverted_index.match_lists_for(&assignment, k);
        assert_eq!(match_list.size(), expected);
    }

    #[test_case(0, 0 ; "no match k=0")]
    #[test_case(1, 1 ; "match k=1")]
    #[test_case(2, 0 ; "no match k=2")]
    #[test_case(3, 0 ; "no match k=3")]
    #[test_case(4, 0 ; "no match k=4")]
    #[test_case(5, 0 ; "no match k=5")]
    fn conjunction_index_match_list_one_of_four_term_assignment(
        k: usize,
        expected: usize,
    ) {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(conj(c0()));

        let assignment = vec![
            kv("age", 3),
            kv("state", "CA"),
            kv("gender", "M"),
            kv("income", "High"),
        ];

        let match_list = inverted_index.match_lists_for(&assignment, k);
        assert_eq!(match_list.size(), expected);
    }

    #[test_case(0, 0 ; "no match k=0")]
    #[test_case(1, 0 ; "no match k=1")]
    #[test_case(2, 2 ; "match k=2")]
    #[test_case(3, 0 ; "no match k=3")]
    #[test_case(4, 0 ; "no match k=4")]
    #[test_case(5, 0 ; "no match k=5")]
    fn conjunction_index_match_list_two_of_two_term_assignment(
        k: usize,
        expected: usize,
    ) {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(conj(c1()));

        let assignment = vec![kv("age", 3), kv("state", "NY")];

        let match_list = inverted_index.match_lists_for(&assignment, k);
        assert_eq!(match_list.size(), expected);
    }

    #[test_case(0, 2 ; "state and zero lines k=0")]
    #[test_case(1, 1 ; "one match k=1")]
    #[test_case(2, 3 ; "three matches k=2")]
    #[test_case(3, 0 ; "no match k=3")]
    fn conjunction_index_match_list_multi_term_assignment(
        k: usize,
        expected: usize,
    ) {
        let mut inverted_index = ConjunctionIndex::new();
        // |---+-------------+------------------------+
        // | K |  Key        | Posting List           |
        // |---+-------------+------------------------+
        // | 0 | (state, CA) | (6, /∈)                |
        // |   | zero        | (6, ∈)                 |
        // |---+-------------+------------------------+
        // | 1 | (age, 3)    | (5, ∈)                 |
        // |---+-------------+------------------------+
        // | 2 | (age, 3)    | (1, ∈)  (2, ∈)  (3, ∈) |
        // |   | (state, CA) | (3, /∈) (4, ∈)         |
        // |   | (gender, M) | (3, ∈)  (4, ∈)         |
        // |---+-------------+------------------------+
        inverted_index.insert(conj(c1()));
        inverted_index.insert(conj(c2()));
        inverted_index.insert(conj(c3()));
        inverted_index.insert(conj(c4()));
        inverted_index.insert(conj(c5()));
        inverted_index.insert(conj(c6()));

        let assignment =
            vec![kv("age", 3), kv("state", "CA"), kv("gender", "M")];

        let match_list = inverted_index.match_lists_for(&assignment, k);
        print!("match_list: {:?}", match_list);
        assert_eq!(match_list.size(), expected);
    }

    #[test_case(c0() ; "single term match")]
    #[test_case(c4() ; "double term match")]
    #[test_case(c5() ; "single two item term match")]
    fn conjunction_index_match_iter_matches_assignment(conjunction: Vec<Term>) {
        let mut inverted_index = ConjunctionIndex::new();
        inverted_index.insert(conj(conjunction));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&[kv("age", 3), kv("state", "CA"), kv("gender", "M")])
            .collect();

        assert_eq!(matches, vec![0]);
    }

    #[test_case(c1() ; "one of two terms match 1")]
    #[test_case(c2() ; "one of two terms match 2")]
    #[test_case(c3() ; "one of three terms not match")]
    #[test_case(c6() ; "one item one term not match")]
    fn conjunction_index_match_iter_mismatches_assignment(
        conjunction: Vec<Term>,
    ) {
        let mut inverted_index = ConjunctionIndex::new();
        inverted_index.insert(conj(conjunction));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&[kv("age", 3), kv("state", "CA"), kv("gender", "M")])
            .collect();
        assert_eq!(matches.len(), 0);
    }

    #[test]
    fn conjunction_index_match_iter_multi_term_assignment() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(conj(c0()));
        inverted_index.insert(conj(c1()));
        inverted_index.insert(conj(c2()));
        inverted_index.insert(conj(c3()));
        inverted_index.insert(conj(c4()));
        inverted_index.insert(conj(c5()));
        inverted_index.insert(conj(c6()));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&[kv("age", 3), kv("state", "CA"), kv("gender", "M")])
            .collect();

        assert_eq!(matches.len(), 3);
        println!("matches: {:?}", matches);
    }

    /// A multi-valued assignment hits `tag ∈ {a, b}` through two values of
    /// one attribute; the conjunction is still yielded only once.
    #[test]
    fn conjunction_index_match_iter_multivalued_assignment_yields_one_match() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(conj(vec![Term::is_in(
            "tag",
            vec![
                Value::String("a".to_string()),
                Value::String("b".to_string()),
            ],
        )]));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&[kv("tag", "a"), kv("tag", "b")])
            .collect();

        assert_eq!(matches, vec![0]);
    }

    /// Two values of one attribute must not stand in for a second one:
    /// `tag ∈ {a, b} ∧ color ∈ {red}` needs `color`, which is absent.
    #[test]
    fn conjunction_index_match_iter_multivalued_key_counts_once_toward_k() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(conj(vec![
            Term::is_in(
                "tag",
                vec![
                    Value::String("a".to_string()),
                    Value::String("b".to_string()),
                ],
            ),
            Term::is_in("color", vec![Value::String("red".to_string())]),
        ]));

        let tags = vec![kv("tag", "a"), kv("tag", "b")];
        let matches: Vec<ConjunctionId> =
            inverted_index.match_iter(&tags).collect();
        assert!(matches.is_empty(), "color is absent, got {:?}", matches);

        let mut with_color = tags.clone();
        with_color.push(kv("color", "red"));
        let matches: Vec<ConjunctionId> =
            inverted_index.match_iter(&with_color).collect();
        assert_eq!(matches, vec![0]);
    }

    /// `tag ∈ {a} ∧ tag ∉ {b}` fails when the assignment carries `tag = b`
    /// alongside `tag = a`: the excluded value knocks it out.
    #[test]
    fn conjunction_index_match_iter_multivalued_key_negation_wins() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(conj(vec![
            Term::is_in("tag", vec![Value::String("a".to_string())]),
            Term::not_in("tag", vec![Value::String("b".to_string())]),
        ]));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&[kv("tag", "a"), kv("tag", "b")])
            .collect();
        assert!(matches.is_empty(), "tag = b is excluded, got {:?}", matches);
    }

    // ---- Fixed defects ----------------------------------------------------

    /// `state ∉ {CA, NY}` is a size-0 conjunction. It matches an assignment
    /// that hits none of its negative postings.
    #[test]
    fn conjunction_index_match_iter_all_negative_conjunction_matches() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(conj(c6()));

        let matches: Vec<ConjunctionId> =
            inverted_index.match_iter(&[kv("state", "TX")]).collect();

        assert_eq!(matches, vec![0]);
    }

    /// With the negated attribute absent from the assignment, `state ∉ {CA, NY}` is
    /// vacuously satisfied.
    #[test]
    fn conjunction_index_match_iter_all_negative_conjunction_key_absent() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(conj(c6()));

        let matches: Vec<ConjunctionId> =
            inverted_index.match_iter(&[kv("age", 3)]).collect();

        assert_eq!(matches, vec![0]);
    }

    /// Only the all-negative conjunction whose exclusions the assignment hits
    /// drops out of bucket 0; the others, and positive ones, are unaffected.
    #[test]
    fn conjunction_index_match_iter_all_negative_conjunction_excluded() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(conj(c6()));
        inverted_index
            .insert(conj(vec![Term::not_in("age", vec![Value::Integer(3)])]));
        inverted_index
            .insert(conj(vec![Term::is_in("age", vec![Value::Integer(3)])]));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&[kv("state", "CA"), kv("age", 4)])
            .collect();
        assert_eq!(matches, vec![1]);

        let matches: Vec<ConjunctionId> =
            inverted_index.match_iter(&[kv("age", 3)]).collect();
        assert_eq!(matches, vec![0, 2]);
    }

    /// `age ∈ {3, 3}` posts one entry, so the id is yielded once.
    #[test]
    fn conjunction_index_match_iter_duplicate_values_in_term() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(conj(vec![Term::is_in(
            "age",
            vec![Value::Integer(3), Value::Integer(3)],
        )]));

        let matches: Vec<ConjunctionId> =
            inverted_index.match_iter(&[kv("age", 3)]).collect();

        assert_eq!(matches, vec![0]);
    }

    /// `b ∈ {2} ∧ b ∉ {3} ∧ b ∈ {2, 3}` simplifies to `b ∈ {2} ∧ b ∉ {3}`,
    /// size 1, which the one match line for `b` can reach.
    #[test]
    fn conjunction_index_match_iter_repeated_positive_key_matches() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(conj(vec![
            Term::is_in("b", vec![Value::Integer(2)]),
            Term::not_in("b", vec![Value::Integer(3)]),
            Term::is_in("b", vec![Value::Integer(2), Value::Integer(3)]),
        ]));

        let matches: Vec<ConjunctionId> =
            inverted_index.match_iter(&[kv("b", 2)]).collect();

        assert_eq!(matches, vec![0]);
    }

    /// `tag ∈ {a, b} ∧ tag ∈ {b, c}` survives simplification. Its first
    /// term posts at ordinal 0 and its second at ordinal 1, so `b` gets one
    /// entry at each.
    #[test]
    fn conjunction_index_posts_each_positive_term_on_a_key_under_its_own() {
        let mut inverted_index = ConjunctionIndex::new();
        let s = |v: &str| Value::String(v.to_string());

        inverted_index.insert(conj(vec![
            Term::is_in("tag", vec![s("a"), s("b")]),
            Term::is_in("tag", vec![s("b"), s("c")]),
        ]));

        let size_2 = |ordinal, v| {
            let probe = PostingKeyRef {
                key: "tag",
                ordinal,
                shift: 0,
                value: ValueRef::String(v),
            };
            inverted_index
                .index
                .get(&probe)
                .map_or(0, |by_size| by_size[2].len())
        };
        assert_eq!([size_2(0, "a"), size_2(0, "b")], [1, 1]);
        assert_eq!(size_2(0, "c"), 0);
        assert_eq!([size_2(1, "b"), size_2(1, "c")], [1, 1]);
        assert_eq!(size_2(1, "a"), 0);
    }

    /// `tag ∈ {a} ∧ tag ∈ {b}` is satisfied by `{tag=a, tag=b}`: each term
    /// gets its own match line (#20).
    #[test]
    fn conjunction_index_match_iter_incomparable_positive_terms_on_one_key() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(conj(vec![
            Term::is_in("tag", vec![Value::String("a".to_string())]),
            Term::is_in("tag", vec![Value::String("b".to_string())]),
        ]));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&[kv("tag", "a"), kv("tag", "b")])
            .collect();

        assert_eq!(matches, vec![0]);
    }

    fn strings(key: &str, values: &[&str]) -> Term {
        Term::is_in(key, values.iter().map(|&v| Value::from(v)).collect())
    }

    fn matches(
        index: &ConjunctionIndex<String>,
        tags: &[&str],
    ) -> Vec<ConjunctionId> {
        let assignment: Vec<_> = tags.iter().map(|&v| kv("tag", v)).collect();
        index.match_iter(&assignment).collect()
    }

    /// Each `∈` term on `tag` needs a value of its own, or one value that
    /// meets both, as `b` does for `{a, b}` and `{b, c}`.
    #[test]
    fn conjunction_index_repeated_positive_terms_each_need_a_value() {
        let mut index = ConjunctionIndex::new();
        index
            .insert(conj(vec![strings("tag", &["a"]), strings("tag", &["b"])]));
        index.insert(conj(vec![
            strings("tag", &["a", "b"]),
            strings("tag", &["b", "c"]),
        ]));
        index.insert(conj(vec![
            strings("tag", &["a"]),
            strings("tag", &["b"]),
            strings("tag", &["c"]),
        ]));

        assert_eq!(matches(&index, &["a"]), Vec::<ConjunctionId>::new());
        assert_eq!(matches(&index, &["b"]), vec![1]);
        assert_eq!(matches(&index, &["a", "c"]), vec![1]);
        assert_eq!(matches(&index, &["a", "b"]), vec![0, 1]);
        assert_eq!(matches(&index, &["a", "b", "c"]), vec![0, 1, 2]);
    }

    /// A `∉` term on the key still disqualifies, with the `∈` terms on
    /// their own lines.
    #[test]
    fn conjunction_index_repeated_positive_terms_with_an_exclusion() {
        let mut index = ConjunctionIndex::new();
        index.insert(conj(vec![
            strings("tag", &["a"]),
            strings("tag", &["b"]),
            Term::not_in("tag", vec![Value::from("x")]),
        ]));

        assert_eq!(matches(&index, &["a", "b"]), vec![0]);
        assert_eq!(
            matches(&index, &["a", "b", "x"]),
            Vec::<ConjunctionId>::new()
        );
    }

    /// `match_iter` borrows the index immutably, so several queries can be in
    /// flight at once.
    /// The index takes any [`Key`], not just field names: here, integer
    /// ids, with a repeated key and an exclusion.
    #[test]
    fn conjunction_index_keyed_by_integers() {
        let term = |key: u32, negated, values: &[i64]| Term {
            key,
            negated,
            values: values.iter().map(|&v| Value::Integer(v)).collect(),
            ranges: Vec::new(),
        };
        let mut index = ConjunctionIndex::<u32>::new();
        let both = index.insert(
            Conjunction::simplify(&[
                term(7, false, &[1]),
                term(7, false, &[2]),
            ])
            .unwrap(),
        );
        let not_3 = index.insert(
            Conjunction::simplify(&[term(7, false, &[1]), term(9, true, &[3])])
                .unwrap(),
        );
        let matches = |pairs: &[(u32, i64)]| {
            let assignment: Vec<_> =
                pairs.iter().map(|&(k, v)| KeyValue::new(k, v)).collect();
            let mut ids: Vec<_> = index.match_iter(&assignment).collect();
            ids.sort_unstable();
            ids
        };

        assert_eq!(matches(&[(7, 1), (7, 2)]), [both, not_3]);
        assert_eq!(matches(&[(7, 1)]), [not_3]);
        assert_eq!(matches(&[(7, 1), (7, 2), (9, 3)]), [both]);
    }

    #[test]
    fn conjunction_index_match_iter_takes_shared_borrow() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(conj(c0()));

        let assignment = vec![kv("age", 3)];
        let first = inverted_index.match_iter(&assignment);
        let second = inverted_index.match_iter(&assignment);

        assert_eq!(first.collect::<Vec<_>>(), vec![0]);
        assert_eq!(second.collect::<Vec<_>>(), vec![0]);
    }

    #[test]
    fn conjunction_index_query_does_not_mutate_the_index() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(conj(c1()));
        let before = inverted_index.posting_list_count();

        let assignment = vec![kv("age", 3)];
        let _ = inverted_index.match_lists_for(&assignment, 0);

        assert_eq!(inverted_index.posting_list_count(), before);
    }

    /// `key ∈ [lo, hi]`.
    fn range(key: &str, lo: i64, hi: i64) -> Term {
        let mut term = Term::is_in(key, vec![]);
        term.ranges
            .push(crate::core::term::Interval::new(lo, hi).unwrap());
        term
    }

    #[test]
    fn conjunction_index_matches_ranges() {
        let mut index = ConjunctionIndex::new();
        let r0 = index.insert(conj(vec![range("age", 5, 12)]));
        let r1 = index.insert(conj(vec![range("age", 20, i64::MAX)]));
        let r2 = index.insert(conj(vec![Term::is_in("age", vec![8.into()])]));
        let r3 = index.insert(conj(vec![
            range("age", 5, 12),
            Term::is_in("state", vec!["CA".into()]),
        ]));
        let matches = |assignment: &[KeyValue<'_, String>]| {
            let mut ids: Vec<_> = index.match_iter(assignment).collect();
            ids.sort_unstable();
            ids
        };
        assert_eq!(matches(&[kv("age", 10), kv("state", "CA")]), [r0, r3]);
        assert_eq!(matches(&[kv("age", 8)]), [r0, r2]);
        assert_eq!(matches(&[kv("age", 13)]), []);
        assert_eq!(matches(&[kv("age", 27)]), [r1]);
        assert_eq!(matches(&[kv("age", i64::MAX)]), [r1]);
        // A string value is never in a range.
        assert_eq!(matches(&[kv("age", "10")]), []);
    }

    /// The example the wiki's RANGE-PREDICATES page traces: its block
    /// counts, ordinals, shifts and both queries.
    #[test]
    fn conjunction_index_range_walkthrough() {
        let shifts = |r: Term| {
            let mut s: Vec<u8> = r
                .ranges
                .iter()
                .flat_map(|&iv| range::blocks(iv))
                .map(|b| b.shift)
                .collect();
            s.dedup();
            s
        };
        assert_eq!(
            range::blocks(range("age", 14, i64::MAX).ranges[0]).count(),
            219
        );
        assert_eq!(
            range::blocks(range("age", i64::MIN, 29).ranges[0]).count(),
            23
        );
        assert_eq!(shifts(range("age", i64::MIN, 29)), [60, 4, 0]);

        let mut index = ConjunctionIndex::new();
        let mut r3 = range("age", 14, i64::MAX);
        r3.negated = true;
        let r0 = index.insert(conj(vec![range("age", 14, i64::MAX)]));
        let r1 = index.insert(conj(vec![range("age", i64::MIN, 29)]));
        let r2c =
            conj(vec![range("age", 14, i64::MAX), range("age", i64::MIN, 29)]);
        // `(-∞, 29]` sorts first, so it's ordinal 0.
        assert_eq!(r2c.terms()[0], range("age", i64::MIN, 29));
        let r2 = index.insert(r2c);
        let r3 = index.insert(conj(vec![r3]));
        assert_eq!(index.max_ordinal, 1);
        // Shifts 4 to 60.
        assert_eq!(index.shifts["age"], 0x0888_8888_8888_8888);

        let matches = |assignment: &[KeyValue<'_, String>]| {
            let mut ids: Vec<_> = index.match_iter(assignment).collect();
            ids.sort_unstable();
            ids
        };
        assert_eq!(matches(&[kv("age", 25)]), [r0, r1, r2]);
        assert_eq!(matches(&[kv("age", 10), kv("age", 40)]), [r0, r1, r2]);
        assert_eq!(matches(&[]), [r3]);
    }

    /// `age ∉ [21, MAX]`: rejects an age in the range, as an exclusion
    /// does, and holds without one.
    #[test]
    fn conjunction_index_excludes_ranges() {
        let mut index = ConjunctionIndex::new();
        let mut excluded = range("age", 21, i64::MAX);
        excluded.negated = true;
        let id = index.insert(conj(vec![excluded]));
        let matches = |assignment: &[KeyValue<'_, String>]| {
            index.match_iter(assignment).collect::<Vec<_>>()
        };
        assert_eq!(matches(&[kv("age", 30)]), []);
        assert_eq!(matches(&[kv("age", 20)]), [id]);
        assert_eq!(matches(&[]), [id]);
    }

    /// Ranges post blocks only under their own key, so other keys' values
    /// aren't looked up at any shift.
    #[test]
    fn conjunction_index_records_shifts_per_key() {
        let mut index = ConjunctionIndex::new();
        index.insert(conj(vec![range("age", 0, 1000)]));
        index.insert(conj(vec![Term::is_in("zip", vec![5.into()])]));
        assert_eq!(index.shifts.len(), 1);
        assert_eq!(index.shifts["age"], (1 << 3) | (1 << 7));
    }

    mod brute_force {
        use proptest::prelude::*;

        use super::*;

        const KEYS: [&str; 2] = ["a", "b"];

        /// A range end: small, so ranges overlap the values, or far out,
        /// so blocks reach high shifts.
        fn arb_end() -> impl Strategy<Value = i64> {
            prop_oneof![
                4 => -2i64..=40,
                1 => Just(i64::MIN),
                1 => Just(i64::MAX),
                1 => any::<i64>(),
            ]
        }

        /// A term on one of two keys with values from `1..=3`, often
        /// repeating a key so conjunctions get several terms on one. One
        /// in three also holds a range.
        fn arb_term() -> impl Strategy<Value = Term> {
            (
                0..KEYS.len(),
                any::<bool>(),
                prop::collection::vec(1i64..=3, 0..=2),
                prop::option::weighted(0.33, (arb_end(), arb_end())),
            )
                .prop_map(|(k, negated, values, range)| {
                    let values =
                        values.into_iter().map(Value::Integer).collect();
                    let mut term = Term::new(KEYS[k], negated, values);
                    term.ranges.extend(range.and_then(|(a, b)| {
                        crate::core::term::Interval::new(a.min(b), a.max(b))
                    }));
                    term
                })
        }

        /// An assigned value: near the terms' values and ranges, at the
        /// ends of `i64`, or anywhere.
        fn arb_value() -> impl Strategy<Value = i64> {
            prop_oneof![
                6 => -2i64..=40,
                1 => Just(i64::MIN),
                1 => Just(i64::MAX),
                1 => any::<i64>(),
            ]
        }

        /// Each key with zero to three values.
        fn arb_assignment()
        -> impl Strategy<Value = Vec<KeyValue<'static, String>>> {
            prop::collection::vec(prop::collection::vec(arb_value(), 0..=3), 2)
                .prop_map(|per_key| {
                    KEYS.iter()
                        .zip(per_key)
                        .flat_map(|(key, values)| {
                            values.into_iter().map(move |v| kv(key, v))
                        })
                        .collect()
                })
        }

        /// `∈`: some assigned value of the key is in the set. `∉`: none is.
        fn holds(
            conjunction: &Conjunction,
            assignment: &[KeyValue<'_, String>],
        ) -> bool {
            conjunction.terms().iter().all(|t| {
                let hit = assignment
                    .iter()
                    .any(|kv| kv.key == t.key && t.contains(kv.value));
                hit != t.negated
            })
        }

        proptest! {
            /// The index returns exactly the conjunctions an assignment
            /// satisfies, repeated keys (#20) and ranges included.
            #[test]
            fn match_iter_agrees_with_evaluation(
                conjunctions in prop::collection::vec(
                    prop::collection::vec(arb_term(), 1..=4), 1..=8),
                assignment in arb_assignment(),
            ) {
                let conjunctions: Vec<Conjunction> = conjunctions
                    .iter()
                    .filter_map(Conjunction::simplify)
                    .collect();
                let mut index = ConjunctionIndex::new();
                for c in &conjunctions {
                    index.insert(c.clone());
                }
                let expected: Vec<ConjunctionId> = conjunctions
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| holds(c, &assignment))
                    .map(|(id, _)| id)
                    .collect();
                let mut found: Vec<_> = index.match_iter(&assignment).collect();
                found.sort_unstable();
                prop_assert_eq!(found, expected);
            }
        }
    }
}
