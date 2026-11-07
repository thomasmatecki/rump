//! Query-time k-way merge over posting lists.

use std::ops::{Index, IndexMut};

#[cfg(test)]
use super::posting::PostingList;
use super::posting::{ConjunctionId, PostingEntry};

/// A position in one posting list, borrowed from the index. Moving it only
/// changes `pos`; the list itself is never copied or modified.
///
/// ```text
/// postings: [ 1 ][ 3 ][¬4 ][ 8 ][ 9 ][12 ]     (¬ = negated entry)
///                      ↑
///                     pos = 2, current() = ¬4
///
/// step_past(4):  pos → 3, current() = 8
/// seek(10):      pos → 5, current() = 12      (first id ≥ 10)
/// seek(13):      pos → 6, current() = None    (past the end: exhausted)
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
struct Cursor<'a> {
    pos: usize,
    postings: &'a [PostingEntry],
}

impl<'a> Cursor<'a> {
    fn new(postings: &'a [PostingEntry]) -> Self {
        Self { pos: 0, postings }
    }

    #[inline]
    fn current(&self) -> Option<&'a PostingEntry> {
        self.postings.get(self.pos)
    }

    /// Moves to the first entry with an id of at least `conj_id`.
    #[inline]
    fn seek(&mut self, conj_id: ConjunctionId) {
        // A few steps first: lines usually move together, so most skips are
        // short, and galloping from the start measured 14-52% slower. Then
        // gallop, and binary search the last span.
        let behind = |e: &PostingEntry| e.conj_id() < conj_id;
        for _ in 0..4 {
            if !self.current().is_some_and(behind) {
                return;
            }
            self.pos += 1;
        }
        let rest = &self.postings[self.pos..];
        let mut hi = 1;
        while hi < rest.len() && behind(&rest[hi]) {
            hi *= 2;
        }
        let hi = hi.min(rest.len());
        self.pos += hi / 2 + rest[hi / 2..hi].partition_point(behind);
    }

    #[inline]
    fn step_past(&mut self, conj_id: ConjunctionId) {
        while self.current().is_some_and(|e| e.conj_id() == conj_id) {
            self.pos += 1;
        }
    }
}

/// One key of the assignment, read as a single sorted stream of entries: the
/// merge of the posting lists of every value the assignment gives that key.
/// [`MatchList`] needs exactly one line per key, because `k` counts keys,
/// not values. Lines compare by their head, exhausted lines last.
///
/// A key with one value, e.g. `{city='NYC'}`, is one cursor and nothing else:
///
/// ```text
/// first   (city,NYC)  [ 2 ][ 5 ][ 9 ]
///                       ↑
/// rest    []                              no allocation
/// head    2
/// ```
///
/// A key with several values, e.g. `{tag='a' tag='b'}`, gets a cursor per
/// value, and `head` is the smallest entry under any of them:
///
/// ```text
/// first   (tag,a)  [ 1 ][ 4 ][ 7 ][ 9 ]
///                    ↑
/// rest[0] (tag,b)  [ 2 ][¬4 ][ 8 ]
///                    ↑
/// head    min(1, 2) = 1
/// ```
///
/// As the line advances, it yields each id once, whichever lists have it:
///
/// ```text
///                 first    rest[0]   head
/// start           1        2         1
/// advance()       4        2         2     only `first` was on 1
/// advance()       4        ¬4        ¬4    ¬4 sorts before 4: the negation wins
/// advance()       7        8         7     both step past 4: 4 is seen once
/// skip_to(9)      9        (end)     9     every cursor seeks; (tag,b) runs out
/// advance()       (end)    (end)     None  exhausted
/// ```
///
/// Why the three fields:
///
/// - `first` and `rest` split the cursors so the common case costs nothing.
///   Most keys have one value, and a cursor stored inline in `first` with an
///   empty `rest` needs no heap allocation, where a `Vec` of all the cursors
///   would allocate for every line of every query. Only a multi-valued key
///   fills `rest`, and even then it reuses a buffer from a `CursorPool`.
/// - `head` caches the minimum over the cursors. [`MatchList`] reads a line's
///   current entry many times per step (to find the candidate, to compare
///   lines, to refresh its sort key) but moves it far less often, so the
///   minimum is recomputed only when the line moves. For a one-value line
///   it's simply `first`'s entry; the cache matters for merged lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchLine<'a> {
    /// The first value's list. Inline, so a one-value key allocates nothing.
    first: Cursor<'a>,
    /// The key's other values' lists; empty, and unallocated, for one list.
    /// Taken from, and given back to, a [`CursorPool`].
    rest: Vec<Cursor<'a>>,
    /// The smallest entry under any cursor, or `None` once every cursor is
    /// exhausted. Recomputed whenever the line moves.
    head: Option<PostingEntry>,
}

impl<'a> MatchLine<'a> {
    pub fn new(postings: &'a [PostingEntry]) -> Self {
        Self::with_cursors(Cursor::new(postings), Vec::new())
    }

    /// Merges the posting lists of several values of the *same* key into one
    /// line, so the key counts once toward `k` however many values the
    /// assignment has for it. The lists are merged as the line advances, not
    /// copied. Entries are deduplicated by `conj_id`; a negated entry wins,
    /// since `key ∉ {..}` fails if any assigned value is excluded.
    ///
    /// Panics if `lists` is empty.
    pub fn merged(lists: &[&'a [PostingEntry]]) -> Self {
        Self::merged_from(lists, &mut CursorPool::default())
    }

    /// Like [`merged`](Self::merged), with the extra cursors' buffer taken
    /// from `pool` rather than allocated.
    pub(super) fn merged_from(
        lists: &[&'a [PostingEntry]],
        pool: &mut CursorPool<'a>,
    ) -> Self {
        let (first, rest) = lists.split_first().expect("at least one list");
        let mut cursors = pool.take();
        cursors.extend(rest.iter().map(|l| Cursor::new(l)));
        Self::with_cursors(Cursor::new(first), cursors)
    }

    fn with_cursors(first: Cursor<'a>, rest: Vec<Cursor<'a>>) -> Self {
        let mut line = Self {
            first,
            rest,
            head: None,
        };
        line.head = line.min_entry();
        line
    }

    fn cursors_mut(&mut self) -> impl Iterator<Item = &mut Cursor<'a>> {
        std::iter::once(&mut self.first).chain(self.rest.iter_mut())
    }

    /// Negated entries sort first within a `conj_id`, so the minimum is the
    /// negation whenever any list has one.
    fn min_entry(&self) -> Option<PostingEntry> {
        std::iter::once(&self.first)
            .chain(&self.rest)
            .filter_map(Cursor::current)
            .min()
            .copied()
    }

    /// Returns the current entry at the cursor, or None if we've reached the
    /// end of the postings (EOL).
    #[inline]
    fn current(&self) -> Option<&PostingEntry> {
        self.head.as_ref()
    }

    /// Moves every list to its first entry with an id of at least `conj_id`.
    #[inline]
    fn skip_to(&mut self, conj_id: ConjunctionId) {
        if self.head.is_some_and(|e| e.conj_id() < conj_id) {
            for cursor in self.cursors_mut() {
                cursor.seek(conj_id);
            }
            self.head = self.min_entry();
        }
    }

    /// Moves every list past the current `conj_id`, so it is seen once.
    #[inline]
    fn advance(&mut self) -> Option<&PostingEntry> {
        if let Some(conj_id) = self.head.map(PostingEntry::conj_id) {
            for cursor in self.cursors_mut() {
                cursor.step_past(conj_id);
            }
            self.head = self.min_entry();
        }
        self.current()
    }
}

impl Ord for MatchLine<'_> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let entry_a = self.current();
        let entry_b = other.current();

        let entry_a_is_none = entry_a.is_none();
        let entry_b_is_none = entry_b.is_none();
        entry_a_is_none
            .cmp(&entry_b_is_none)
            .then(entry_a.cmp(&entry_b))
    }
}

impl PartialOrd for MatchLine<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
/// Spare cursor buffers for merged lines. A query builds its lines again for
/// every size bucket; recycling the last bucket's buffers means each
/// multi-valued key's cursors are allocated once per query, not per bucket.
#[derive(Debug, Default)]
pub(super) struct CursorPool<'a> {
    spare: Vec<Vec<Cursor<'a>>>,
    /// The most buffers a bucket can hand back: one per key.
    keys: usize,
}

impl<'a> CursorPool<'a> {
    /// Allocates nothing until a merged line hands a buffer back, so
    /// single-valued queries never pay for it.
    pub(super) fn for_keys(keys: usize) -> Self {
        Self {
            spare: Vec::new(),
            keys,
        }
    }

    /// Empties `lines`, keeping their cursor buffers for reuse.
    pub(super) fn recycle(&mut self, lines: &mut Vec<MatchLine<'a>>) {
        for line in lines.drain(..) {
            let mut rest = line.rest;
            if rest.capacity() > 0 {
                rest.clear();
                // Sized once, so recycling never grows it.
                if self.spare.capacity() == 0 {
                    self.spare.reserve(self.keys);
                }
                self.spare.push(rest);
            }
        }
    }

    fn take(&mut self) -> Vec<Cursor<'a>> {
        self.spare.pop().unwrap_or_default()
    }
}

/// Matchlist is the fundamental data structure for the conjunction algorithm.
/// It is an iterator over conjunction ids that match a given assignment.
///
/// Scans one size bucket. It yields a `conj_id` that sits on at least `k`
/// lines and on no negated entry. It is single-pass: cursors only advance.
///
/// It borrows the index's posting lists, so the index can't change while a
/// `MatchList` is alive.
#[derive(Debug)]
pub struct MatchList<'a> {
    /// Index of the `k`-th line (`k - 1`). A candidate needs lines `0..=j`.
    j: usize,
    /// The lines, in the order given. They stay put; `order` is what gets
    /// sorted.
    v: Vec<MatchLine<'a>>,
    /// One slot per live line, kept sorted by key. Ordering took most of a query's time on `benches/index.rs` when it
    /// moved whole `MatchLine`s, or compared them through their indices.
    /// Integer keys make each compare a single instruction and each move 16
    /// bytes. A key is refreshed only when its line moves, and exhausted
    /// lines are dropped from the end.
    order: Vec<Slot>,
}

/// A line's current entry, or [`PostingEntry::END`] once it is exhausted.
/// Entries order as the lines do (by `conj_id`, negated before positive), and
/// `END` after all of them, so sorting keys sorts lines. An entry is a single
/// `u32`, so each compare is one integer compare.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub(super) struct SortKey(PostingEntry);

impl SortKey {
    const EXHAUSTED: Self = Self(PostingEntry::END);

    #[inline]
    fn of(line: &MatchLine<'_>) -> Self {
        line.current().map_or(Self::EXHAUSTED, |&e| Self(e))
    }

    /// Whether the entry is on `conj_id`, negated or not. `END` is on no
    /// real id.
    #[inline]
    fn is_on(self, conj_id: ConjunctionId) -> bool {
        self.0.conj_id() == conj_id
    }

    #[inline]
    fn is_exhausted(self) -> bool {
        self == Self::EXHAUSTED
    }
}

/// One entry of [`MatchList`]'s order: a line's key and its index in `v`.
/// `pub(super)` because `MatchIter` hands the buffer between buckets.
#[derive(Debug, Clone, Copy)]
pub(super) struct Slot {
    key: SortKey,
    line: usize,
}

impl<'a> MatchList<'a> {
    /// `k` is the size of the bucket being scanned, not a result count.
    pub fn new(k: usize, v: Vec<MatchLine<'a>>) -> Self {
        Self::with_buffers(k, v, Vec::new())
    }

    /// Like [`new`](Self::new), filling `order` after clearing it, so a caller
    /// scanning several buckets can reuse one allocation; see
    /// [`into_buffers`](Self::into_buffers).
    pub(super) fn with_buffers(
        k: usize,
        v: Vec<MatchLine<'a>>,
        mut order: Vec<Slot>,
    ) -> Self {
        // `k` Is is the number of matches needed to satisfy the assignment. The
        // match list will return a conjunction id if and only if it is present
        // in at least k of the match lines and the operations is not negated.
        // k=0 also needs one line: bucket 0 comes with an always-satisfied
        // line from `ConjunctionIndex::match_lists_for`.
        let j = k.saturating_sub(1);
        order.clear();
        order.extend(v.iter().enumerate().map(|(line, l)| Slot {
            key: SortKey::of(l),
            line,
        }));
        order.sort_unstable_by_key(|s| s.key);
        let mut m = Self { j, v, order };
        m.drop_exhausted();
        m
    }

    /// The `i`-th smallest line's current entry.
    #[inline]
    fn line(&self, i: usize) -> Option<&PostingEntry> {
        self.order.get(i).and_then(|s| self.v[s.line].current())
    }

    // TODO(#23): with 50+ lines, a heap or loser tree behind the first
    // `j + 1` would bound this at O(m log n).
    /// Restores `order` after its first `m` lines moved. Every step moves a
    /// prefix (the lines skipped, or the lines parked on the smallest id) and
    /// leaves the rest sorted, so each moved line is shifted right into the
    /// sorted suffix: about one compare per line when lines advance together,
    /// rather than a sort over all of them.
    ///
    /// This and the other helpers `next` calls are `#[inline(always)]`:
    /// with `Slot` a struct, LLVM's own choice measured ~4% slower on
    /// `skewed`.
    #[inline(always)]
    fn resettle(&mut self, m: usize) {
        let order = &mut self.order[..];
        for i in (0..m).rev() {
            // Most moved lines stay put; writing them back anyway measured
            // 30-60% slower on `skewed`.
            if i + 1 >= order.len() || order[i].key <= order[i + 1].key {
                continue;
            }
            // Hold the moved line and shift smaller ones left past it, one
            // write each, rather than swapping it along.
            let moved = order[i];
            let mut p = i;
            while p + 1 < order.len() && order[p + 1].key < moved.key {
                order[p] = order[p + 1];
                p += 1;
            }
            order[p] = moved;
        }
        self.drop_exhausted();
        debug_assert!(self.order.is_sorted_by_key(|s| s.key));
    }

    /// Exhausted lines sort last and never come back, so later steps can
    /// skip them.
    #[inline(always)]
    fn drop_exhausted(&mut self) {
        while self.order.last().is_some_and(|s| s.key.is_exhausted()) {
            self.order.pop();
        }
    }

    /// Skips entries in the `i`-th smallest line until we find an entry with
    /// `conj_id >= conj_id`
    #[inline(always)]
    fn skip_to(&mut self, i: usize, conj_id: ConjunctionId) {
        let slot = &mut self.order[i];
        let line = &mut self.v[slot.line];

        line.skip_to(conj_id);
        slot.key = SortKey::of(line);
    }

    /// Advances every line parked on `conj_id`, so no line yields it again,
    /// and returns how many there were. `conj_id` must be the smallest id in
    /// `order`, so those lines are its prefix.
    #[inline(always)]
    fn step_off(&mut self, conj_id: ConjunctionId) -> usize {
        // The keys say which lines are parked on `conj_id` without reading
        // the lines, and those lines come first, so stop at the first other.
        let mut m = 0;
        for slot in self.order.iter_mut() {
            if !slot.key.is_on(conj_id) {
                break;
            }
            let line = &mut self.v[slot.line];
            line.advance();
            slot.key = SortKey::of(line);
            m += 1;
        }
        m
    }

    /// Gives back the lines' and the order's buffers so the next bucket can
    /// reuse them.
    pub(super) fn into_buffers(self) -> (Vec<MatchLine<'a>>, Vec<Slot>) {
        (self.v, self.order)
    }

    /// Number of match lines, not number of matches.
    pub fn size(&self) -> usize {
        self.v.len()
    }
}

/// By position in the lines given to [`MatchList::new`], not sorted order.
impl<'a> Index<usize> for MatchList<'a> {
    type Output = MatchLine<'a>;

    fn index(&self, index: usize) -> &Self::Output {
        &self.v[index]
    }
}

impl IndexMut<usize> for MatchList<'_> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.v[index]
    }
}

impl Iterator for MatchList<'_> {
    type Item = ConjunctionId;
    /// The meat and potatoes.
    ///
    /// Returns the next conjunction id in this bucket that matches, in
    /// ascending id order, or `None` once no more can.
    ///
    /// A `conj_id` matches when it sits on at least `k` lines (one line per
    /// assignment key, so `k` distinct keys hit it) and on no negated entry.
    ///
    /// # How it works
    ///
    /// `order` keeps the lines sorted by the entry under each cursor: by
    /// `conj_id`, a negated entry first within an id, exhausted lines dropped.
    /// So `line(0)` is the smallest id still in play and `line(j)` is the
    /// `k`-th smallest. Fewer than `k` lines can be on anything smaller than
    /// `line(j)`'s id, `conj_j`, so it is the next candidate. Each step is one
    /// of:
    ///
    /// 1. **`line(0)` is behind `conj_j`:** ids below `conj_j` can't reach
    ///    `k` lines, so skip lines `0..=j` forward to `conj_j`.
    /// 2. **`line(0)` is on `conj_j` and negated:** `k` lines are on it, but
    ///    one excludes it (`key ∉ {..}`), so step every line off it.
    /// 3. **`line(0)` is on `conj_j` and positive:** lines `0..=j` all hold
    ///    it and none is negated (a negation would sort first), so it
    ///    matches. Step *every* line off it, including any beyond `j`, so it
    ///    isn't yielded twice, then return it.
    ///
    /// After each step only a prefix of `order` has moved, and only forward,
    /// so `resettle` restores the order without a full sort.
    ///
    /// With `k = 2` and lines `A = [1, 3, 5]`, `B = [3, ¬5]`, `C = [5]`:
    ///
    /// ```text
    /// order          line(0)  line(j)  step
    /// A1  B3  C5       1        3      1: skip A to 3
    /// A3  B3  C5       3        3      3: match 3, step A and B off it
    /// B¬5 A5  C5       ¬5       5      2: step all off 5
    /// (all exhausted)                  line(j) is None: done
    /// ```
    ///
    /// Yields `3`. `5` is on three lines but `B` excludes it.
    ///
    /// Cursors only advance, so each posting entry is passed at most once
    /// over the whole iteration.
    fn next(&mut self) -> Option<Self::Item> {
        // Lines are kept in order, so the candidate is the `k`-th smallest
        // entry. Running out of lines before `j` ends the bucket.
        while let Some(conj_j) = self.line(self.j).map(|e| e.conj_id()) {
            let first = *self.line(0)?;
            if first.conj_id() == conj_j {
                // Lines `0..=j` are all on `conj_j`: `k` keys hit it.
                if first.is_negated() {
                    // Case 2: a negated entry sorts first, so one of the
                    // keys excludes `conj_j`. Move every line past it.
                    let m = self.step_off(conj_j);
                    self.resettle(m);
                } else {
                    // Case 3: a match. Advance every line parked on
                    // `conj_j`, not just the first `k`, or the surplus would
                    // yield it again.
                    let m = self.step_off(conj_j);
                    self.resettle(m);

                    return Some(conj_j);
                }
            } else {
                // Case 1: fewer than `k` lines are on anything below
                // `conj_j`, so bring lines `0..=j` up to it.
                for i in 0..=self.j {
                    self.skip_to(i, conj_j);
                }
                self.resettle(self.j + 1);
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// A line over `entries`, leaked so it outlives the test's `MatchList`.
    fn line(entries: PostingList) -> MatchLine<'static> {
        MatchLine::new(entries.leak())
    }

    /// Past the linear steps, `seek` gallops: check it lands where a linear
    /// scan would, for every target and starting point, on a list long
    /// enough to gallop through.
    #[test]
    fn cursor_seek_matches_linear_scan() {
        let postings: PostingList = (0..300)
            .map(|i| PostingEntry::new(i * 3, i % 5 == 0))
            .collect();
        for start in [0, 1, 7, 100] {
            for target in 0..=905 {
                let mut cursor = Cursor {
                    pos: start,
                    postings: &postings,
                };
                cursor.seek(target);
                let linear = start
                    + postings[start..]
                        .iter()
                        .take_while(|e| e.conj_id() < target)
                        .count();
                assert_eq!(
                    cursor.pos, linear,
                    "start {start}, target {target}"
                );
            }
        }
    }

    /// The worked example in the docs on `MatchLine`: `tag='a'` and
    /// `tag='b'` merged into one line.
    #[test]
    fn match_line_doc_example() {
        let e = PostingEntry::new;
        let a = vec![e(1, false), e(4, false), e(7, false), e(9, false)];
        let b = vec![e(2, false), e(4, true), e(8, false)];
        let mut m = MatchLine::merged(&[&a, &b]);
        let head = |m: &MatchLine| m.current().copied();

        assert_eq!(head(&m), Some(e(1, false)));
        m.advance();
        assert_eq!(head(&m), Some(e(2, false)));
        m.advance();
        assert_eq!(head(&m), Some(e(4, true)), "the negation wins");
        m.advance();
        assert_eq!(head(&m), Some(e(7, false)), "4 is seen once");
        m.skip_to(9);
        assert_eq!(head(&m), Some(e(9, false)));
        m.advance();
        assert_eq!(head(&m), None);
    }

    /// The worked example in the docs on `MatchList::next`.
    #[test]
    fn next_doc_example() {
        let e = PostingEntry::new;
        let m = MatchList::new(
            2,
            vec![
                line(vec![e(1, false), e(3, false), e(5, false)]),
                line(vec![e(3, false), e(5, true)]),
                line(vec![e(5, false)]),
            ],
        );
        assert_eq!(m.collect::<Vec<_>>(), vec![3]);
    }

    #[test]
    fn next_returns_none_for_empty_match_list() {
        let mut m = MatchList::new(0, vec![]);
        m.next();
        assert_eq!(m.next(), None);
    }

    #[test]
    fn next_returns_none_for_k_equal_two() {
        let mut m =
            MatchList::new(2, vec![line(vec![PostingEntry::new(0, false)])]);
        assert_eq!(m.next(), None);
    }

    #[test]
    fn next_returns_conj_id_for_single_element() {
        let conj_id = 42;

        let mut m = MatchList::new(
            1,
            vec![line(vec![PostingEntry::new(conj_id, false)])],
        );
        assert_eq!(m.next(), Some(conj_id));
    }

    #[test]
    fn next_returns_some_after_skip_matching_entries() {
        let conj_id = 42;

        let mut m = MatchList::new(
            2,
            vec![
                line(vec![
                    PostingEntry::new(41, false),
                    PostingEntry::new(conj_id, false),
                ]),
                line(vec![PostingEntry::new(conj_id, false)]),
            ],
        );

        assert_eq!(m.next(), Some(conj_id));
        assert!(m.next().is_none());
    }

    #[test]
    fn next_returns_some_twice_after_skip_matching_entries() {
        let conj_id0 = 42;
        let conj_id1 = 43;

        let mut m = MatchList::new(
            2,
            vec![
                line(vec![
                    PostingEntry::new(conj_id0, false),
                    PostingEntry::new(conj_id1, false),
                ]),
                line(vec![
                    PostingEntry::new(conj_id0, false),
                    PostingEntry::new(conj_id1, false),
                ]),
            ],
        );

        assert_eq!(m.next(), Some(conj_id0));
        assert_eq!(m.next(), Some(conj_id1));
        assert_eq!(m.next(), None);
    }

    #[test]
    fn next_returns_some_twice_after_skip_one_matching_entries() {
        let conj_id0 = 42;
        let conj_id1 = 43;
        let conj_id2 = 44;

        let mut m = MatchList::new(
            1,
            vec![
                line(vec![
                    PostingEntry::new(conj_id0, false),
                    PostingEntry::new(conj_id1, false),
                ]),
                line(vec![
                    PostingEntry::new(conj_id0, false),
                    PostingEntry::new(conj_id1, false),
                ]),
                line(vec![
                    PostingEntry::new(conj_id1, false),
                    PostingEntry::new(conj_id2, false),
                ]),
            ],
        );

        assert_eq!(m.next(), Some(conj_id0));
        assert_eq!(m.next(), Some(conj_id1));
        assert_eq!(m.next(), Some(conj_id2));
        assert_eq!(m.next(), None);
    }

    #[test]
    fn next_returns_none_for_k_greater_than_len() {
        let conj_id = 42;

        let mut m = MatchList::new(
            3,
            vec![
                line(vec![
                    PostingEntry::new(41, false),
                    PostingEntry::new(conj_id, false),
                ]),
                line(vec![PostingEntry::new(conj_id, false)]),
            ],
        );

        assert_eq!(m.next(), None);
    }

    #[test]
    fn next_skips_conj_id_with_negated_entry() {
        let mut m = MatchList::new(
            1,
            vec![
                line(vec![
                    PostingEntry::new(1, false),
                    PostingEntry::new(2, false),
                ]),
                line(vec![PostingEntry::new(1, true)]),
            ],
        );
        assert_eq!(m.next(), Some(2));
        assert_eq!(m.next(), None);
    }

    #[test]
    fn merged_line_yields_each_conj_id_once_in_order() {
        let a: PostingList =
            vec![PostingEntry::new(1, false), PostingEntry::new(3, false)];
        let b: PostingList = vec![
            PostingEntry::new(1, false),
            PostingEntry::new(2, false),
            PostingEntry::new(4, false),
        ];

        let m = MatchList::new(1, vec![MatchLine::merged(&[&a, &b])]);

        assert_eq!(m.collect::<Vec<_>>(), vec![1, 2, 3, 4]);
    }

    /// `key ∉ {..}` fails if any assigned value is excluded, so a negated
    /// entry in one list knocks out the positive one in another.
    #[test]
    fn merged_line_negation_wins() {
        let a: PostingList =
            vec![PostingEntry::new(1, false), PostingEntry::new(2, false)];
        let b: PostingList = vec![PostingEntry::new(1, true)];

        let m = MatchList::new(1, vec![MatchLine::merged(&[&a, &b])]);

        assert_eq!(m.collect::<Vec<_>>(), vec![2]);
    }

    proptest! {
        /// `SortKey` order is the lines' own order.
        #[test]
        fn sort_key_of_matches_line_order(
            a in prop::option::of((0usize..50, any::<bool>())),
            b in prop::option::of((0usize..50, any::<bool>())),
        ) {
            let line_of = |e: Option<(usize, bool)>| {
                line(e.map(|(id, n)| PostingEntry::new(id, n)).into_iter().collect())
            };
            let (a, b) = (line_of(a), line_of(b));
            prop_assert_eq!(SortKey::of(&a).cmp(&SortKey::of(&b)), a.cmp(&b));
        }

        /// `next` yields, in order, each id on at least `k` lines (at least
        /// one for k=0) with no negated entry: the same as counting.
        #[test]
        fn next_matches_brute_force(
            k in 0usize..5,
            lines in prop::collection::vec(
                prop::collection::btree_map(0usize..30, prop::bool::weighted(0.2), 0..15),
                0..8,
            ),
        ) {
            let mut expected = Vec::new();
            for id in 0..30 {
                let on: Vec<bool> =
                    lines.iter().filter_map(|l| l.get(&id).copied()).collect();
                if on.len() >= k.max(1) && !on.contains(&true) {
                    expected.push(id);
                }
            }

            let m = MatchList::new(
                k,
                lines
                    .iter()
                    .map(|l| {
                        line(l.iter().map(|(&id, &n)| PostingEntry::new(id, n)).collect())
                    })
                    .collect(),
            );
            prop_assert_eq!(m.collect::<Vec<_>>(), expected);
        }
    }

    /// A match advances every line parked on the id, not just the first k.
    /// With k=1 and two lines on conj 42, the surplus line must not re-fire.
    #[test]
    fn next_yields_each_conj_id_at_most_once() {
        let conj_id = 42;

        let m = MatchList::new(
            1,
            vec![
                line(vec![PostingEntry::new(conj_id, false)]),
                line(vec![PostingEntry::new(conj_id, false)]),
            ],
        );

        let ids: Vec<ConjunctionId> = m.collect();
        assert_eq!(ids, vec![conj_id]);
    }
}
