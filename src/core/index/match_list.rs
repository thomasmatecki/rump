//! Query-time k-way merge over posting lists.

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
#[derive(Debug)]
pub(super) struct Cursor<'a> {
    pos: usize,
    postings: &'a [PostingEntry], // borrowed from the index, never copied or modified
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

/// One field of the assignment, read as a single sorted stream of
/// entries: the merge of the posting lists of every value the assignment
/// gives that field. [`MatchList`] needs exactly one line per field,
/// because `k` counts fields, not values.
///
/// A line doesn't remember its current entry. Each move returns the new
/// one, and [`MatchList`] keeps it in the line's `SortKey`, so the entry is
/// cached in one place.
///
/// A field with one value, e.g. `{city='NYC'}`, is one cursor and
/// nothing else:
///
/// ```text
/// Single  (city,NYC)  [ 2 ][ 5 ][ 9 ]       current 2
///                       ↑
/// ```
///
/// A field with several values, e.g. `{tag='a' tag='b'}`, gets a
/// cursor per value, and its current entry is the smallest under any of
/// them:
///
/// ```text
/// Merged  (tag,a)  [ 1 ][ 4 ][ 7 ][ 9 ]
///                    ↑
///         (tag,b)  [ 2 ][¬4 ][ 8 ]          current min(1, 2) = 1
///                    ↑
/// ```
///
/// As the line advances, it yields each id once, whichever lists have it:
///
/// ```text
///                     (tag,a)  (tag,b)  returns
/// start               1        2        1
/// advance_past(1)     4        2        2     only (tag,a) was on 1
/// advance_past(2)     4        ¬4       ¬4    ¬4 sorts before 4: the negation wins
/// advance_past(4)     7        8        7     both step past 4: 4 is seen once
/// skip_to(9)          9        (end)    9     every cursor seeks; (tag,b) runs out
/// advance_past(9)     (end)    (end)    None  exhausted
/// ```
///
/// Why two variants: a one-value field needs no merging, so `Single` holds
/// its cursor inline: it allocates nothing, and each move is one cursor
/// operation with no minimum to take. `Merged` allocates a vec only when
/// assignment field has several values, and its buffer comes from a
/// `CursorPool`.
#[derive(Debug)]
pub(super) enum MatchLine<'a> {
    /// One value for the field: its list's cursor.
    Single(Cursor<'a>),
    /// Several values for the field: one cursor per value's list. Taken
    /// from, and given back to, a [`CursorPool`].
    Merged(Vec<Cursor<'a>>),
}

impl<'a> MatchLine<'a> {
    pub(super) fn new(postings: &'a [PostingEntry]) -> Self {
        Self::Single(Cursor::new(postings))
    }

    /// Merges the posting lists of several values of the *same* field
    /// into one line, so the field counts once toward `k` however many
    /// values the assignment has for it. The lists are merged as the line
    /// advances, not copied. Entries are deduplicated by `conj_id`; a negated
    /// entry wins, since `key ∉ {..}` fails if any assigned value is
    /// excluded. The cursors' buffer comes from `pool`.
    pub(super) fn merged_from(
        lists: &[&'a [PostingEntry]],
        pool: &mut CursorPool<'a>,
    ) -> Self {
        let mut cursors = pool.take();
        cursors.extend(lists.iter().map(|l| Cursor::new(l)));
        Self::Merged(cursors)
    }

    /// The smallest entry under any cursor, or `None` once every cursor is
    /// exhausted. Negated entries sort first within a `conj_id`, so it is the
    /// negation whenever any list has one.
    #[inline]
    fn current(&self) -> Option<PostingEntry> {
        match self {
            Self::Single(cursor) => cursor.current().copied(),
            Self::Merged(cursors) => {
                cursors.iter().filter_map(Cursor::current).min().copied()
            }
        }
    }

    /// Moves every list to its first entry with an id of at least `conj_id`,
    /// and returns the new current entry.
    #[inline]
    fn skip_to(&mut self, conj_id: ConjunctionId) -> Option<PostingEntry> {
        match self {
            Self::Single(cursor) => cursor.seek(conj_id),
            Self::Merged(cursors) => {
                cursors.iter_mut().for_each(|c| c.seek(conj_id));
            }
        }
        self.current()
    }

    /// Moves every list past `conj_id`, so it is seen once, and returns the
    /// new current entry.
    #[inline]
    fn advance_past(&mut self, conj_id: ConjunctionId) -> Option<PostingEntry> {
        match self {
            Self::Single(cursor) => cursor.step_past(conj_id),
            Self::Merged(cursors) => {
                cursors.iter_mut().for_each(|c| c.step_past(conj_id));
            }
        }
        self.current()
    }
}

/// Spare cursor buffers for merged lines. A query builds its lines again for
/// every size bucket; recycling the last bucket's buffers means each
/// multi-valued field's cursors are allocated once per query, not per
/// bucket.
#[derive(Debug, Default)]
pub(super) struct CursorPool<'a> {
    spare: Vec<Vec<Cursor<'a>>>,
    /// The most buffers a bucket can hand back: one per field.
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
            if let MatchLine::Merged(mut cursors) = line {
                cursors.clear();
                // Sized once, so recycling never grows it.
                if self.spare.capacity() == 0 {
                    self.spare.reserve(self.keys);
                }
                self.spare.push(cursors);
            }
        }
    }

    fn take(&mut self) -> Vec<Cursor<'a>> {
        self.spare.pop().unwrap_or_default()
    }
}

/// An iterator over the conjunction ids in one size bucket that match an
/// assignment; the core of the matching algorithm.
///
/// Scans one size bucket. It yields a `conj_id` that sits on at least `k`
/// lines and on no negated entry. It is single-pass: cursors only advance.
///
/// For example, with `k = 2` (so `j = 1`) and one line per field:
///
/// ```text
/// age:    1  3  5  9
/// state:  3  5 ¬7          (¬ = negated entry)
/// tag:    3  7  9
/// ```
///
/// `order` keeps the lines sorted by their current entry, and slot `j` holds
/// the candidate. Each row is one pass of [`next`](Iterator::next)'s loop:
///
/// ```text
/// order: slots 0..=j | rest    what the pass does
/// age=1    state=3   | tag=3     case 1: slots 0..=j differ, so skip them to 3
/// age=3    state=3   | tag=3     case 3: slots 0..=j are all on 3; step all
///                                three lines off it and yield 3
/// age=5    state=5   | tag=7     case 3: step age and state off 5, yield 5
/// state=¬7 tag=7     | age=9     case 2: ¬7 excludes 7; step state and tag
///                                off it, yield nothing
/// age=9    tag=9     | state=END case 3: step age and tag off 9, yield 9
/// END      END       | END       slot j is exhausted: the bucket is done
/// ```
///
/// It borrows the index's posting lists, so the index can't change while a
/// `MatchList` is alive.
#[derive(Debug)]
pub struct MatchList<'a> {
    /// Index of the `k`-th line (`k - 1`). A candidate needs lines `0..=j`. k
    /// is the bucket's size: how many lines a conjunction must be on.
    j: usize,

    /// The lines, in the order given. They stay put; `order` is what gets
    /// sorted.
    lines: Vec<MatchLine<'a>>,

    /// One slot per live line, kept sorted by key. Ordering took most of a
    /// query's time on `benches/index.rs` when it moved whole `MatchLine`s,
    /// or compared them through their indices.
    ///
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

    /// The key for a line whose current entry is `entry`.
    #[inline]
    fn of(entry: Option<PostingEntry>) -> Self {
        entry.map_or(Self::EXHAUSTED, Self)
    }

    /// The entry, or `None` for an exhausted line.
    #[inline]
    fn entry(self) -> Option<PostingEntry> {
        (!self.is_exhausted()).then_some(self.0)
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
    pub(super) fn new(k: usize, lines: Vec<MatchLine<'a>>) -> Self {
        Self::with_buffers(k, lines, Vec::new())
    }

    /// Like [`new`](Self::new), filling `order` after clearing it, so a caller
    /// scanning several buckets can reuse one allocation; see
    /// [`into_buffers`](Self::into_buffers).
    pub(super) fn with_buffers(
        k: usize,
        lines: Vec<MatchLine<'a>>,
        mut order: Vec<Slot>,
    ) -> Self {
        // A conjunction id is yielded if and only if it is on at least `k`
        // lines and none of them is negated on it. `k = 0` also needs one
        // line: bucket 0 comes with an always-satisfied line from
        // `MatchIter::push_lines`.
        let j = k.saturating_sub(1);
        order.clear();
        order.extend(lines.iter().enumerate().map(|(line, l)| Slot {
            key: SortKey::of(l.current()),
            line,
        }));
        order.sort_unstable_by_key(|s| s.key);
        let mut m = Self { j, lines, order };
        m.drop_exhausted();
        m
    }

    /// The `i`-th smallest line's current entry, read from its key.
    #[inline]
    fn line(&self, i: usize) -> Option<PostingEntry> {
        self.order.get(i).and_then(|s| s.key.entry())
    }

    /// Restores `order` after the lines in its first `m` slots advanced.
    ///
    /// Each step advances only a prefix of `order` (the lines skipped
    /// forward, or the lines stepped off the smallest id) and only forward,
    /// so the slots from `m` on are still sorted. Each advanced line is then
    /// shifted right into that sorted suffix: about one compare per line when
    /// the lines advance together, rather than a sort over all of them.
    ///
    /// This and the other helpers `next` calls are `#[inline(always)]`:
    /// with `Slot` a struct, LLVM's own choice measured ~4% slower on
    /// `skewed`.
    ///
    // TODO(#23): with 50+ lines, a heap or loser tree behind the first
    // `j + 1` would bound this at O(m log n).
    #[inline(always)]
    fn resettle(&mut self, m: usize) {
        let order = &mut self.order[..];
        for i in (0..m).rev() {
            // An advanced line usually still sorts before the next one, so it
            // stays where it is; writing it back anyway measured 30-60% slower
            // on `skewed`.
            if i + 1 >= order.len() || order[i].key <= order[i + 1].key {
                continue;
            }
            // Hold the advanced line and shift smaller ones left past it, one
            // write each, rather than swapping it along.
            let advanced = order[i];
            let mut p = i;
            while p + 1 < order.len() && order[p + 1].key < advanced.key {
                order[p] = order[p + 1];
                p += 1;
            }
            order[p] = advanced;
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
        // Already there: leave the line, and a merged one's minimum, alone.
        if slot.key.0.conj_id() >= conj_id {
            return;
        }
        slot.key = SortKey::of(self.lines[slot.line].skip_to(conj_id));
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
            slot.key = SortKey::of(self.lines[slot.line].advance_past(conj_id));
            m += 1;
        }
        m
    }

    /// Gives back the lines' and the order's buffers so the next bucket can
    /// reuse them.
    pub(super) fn into_buffers(self) -> (Vec<MatchLine<'a>>, Vec<Slot>) {
        (self.lines, self.order)
    }

    /// Number of match lines, not number of matches. Test-only, and here
    /// rather than in a `tests` module because `index`'s tests use it and
    /// only this module can read `lines`.
    #[cfg(test)]
    pub fn size(&self) -> usize {
        self.lines.len()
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
    /// assignment field, so `k` distinct fields hit it) and on no
    /// negated entry.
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
    /// A1  B3  C5        1       3      1: skip A to 3
    /// A3  B3  C5        3       3      3: match 3, step A and B off it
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
        while let Some(entry_j) = self.line(self.j) {
            let conj_j: ConjunctionId = entry_j.conj_id();
            let first = self.line(0)?;

            // Are lines `0..=j`, the first `k`, all on the same conjunction?
            if first.conj_id() == conj_j {
                // `k` fields hit `conj_j`. Whether or not it matches, step
                // every line parked on it off it, not just the first `k`, or
                // the surplus would yield it again.
                let m = self.step_off(conj_j);
                self.resettle(m);
                // Within an id, a negated entry sorts first, so `first` is
                // negated if any line is. If none is, `conj_j` matches (case
                // 3). If one is, a `NOT IN` excludes it (case 2), and the
                // loop moves on to the next candidate.
                if !first.is_negated() {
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
    use crate::core::index::posting::PostingList;

    impl<'a> MatchLine<'a> {
        /// [`merged_from`](Self::merged_from) with a throwaway pool.
        fn merged(lists: &[&'a [PostingEntry]]) -> Self {
            Self::merged_from(lists, &mut CursorPool::default())
        }
    }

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

        assert_eq!(m.current(), Some(e(1, false)));
        assert_eq!(m.advance_past(1), Some(e(2, false)));
        assert_eq!(m.advance_past(2), Some(e(4, true)), "the negation wins");
        assert_eq!(m.advance_past(4), Some(e(7, false)), "4 is seen once");
        assert_eq!(m.skip_to(9), Some(e(9, false)));
        assert_eq!(m.advance_past(9), None);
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
        /// `SortKey` orders lines by their current entry (negated before
        /// positive on one id), exhausted lines last.
        #[test]
        fn sort_key_orders_by_entry_then_exhausted(
            a in prop::option::of((0usize..50, any::<bool>())),
            b in prop::option::of((0usize..50, any::<bool>())),
        ) {
            let entry = |e: Option<(usize, bool)>| {
                e.map(|(id, n)| PostingEntry::new(id, n))
            };
            let (ea, eb) = (entry(a), entry(b));
            let (la, lb) = (line(ea.into_iter().collect()), line(eb.into_iter().collect()));
            let expected = |e: Option<PostingEntry>| (e.is_none(), e);
            prop_assert_eq!(
                SortKey::of(la.current()).cmp(&SortKey::of(lb.current())),
                expected(ea).cmp(&expected(eb))
            );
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
