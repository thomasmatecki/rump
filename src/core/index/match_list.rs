//! Query-time k-way merge over posting lists.

use std::fmt;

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

/// Its current entry and where it is in its list: `¬4 at 2/6`, or
/// `END at 6/6` once exhausted. As the debugger formatters show it.
impl fmt::Display for Cursor<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let entry = self.current().copied().unwrap_or(PostingEntry::END);
        write!(f, "{entry} at {}/{}", self.pos, self.postings.len())
    }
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
/// A line is a run of cursors, one per value, in [`MatchList`]'s one
/// cursor buffer; its [`Slot`] says which run. These functions move a line given
/// that run. A line doesn't remember its current entry: each move returns
/// the new one, and [`MatchList`] keeps it in the line's `SortKey`, so the
/// entry is cached in one place.
///
/// A field with one value, e.g. `{city='NYC'}`, is a run of one cursor,
/// and each move is that cursor's:
///
/// ```text
/// (city,NYC)  [ 2 ][ 5 ][ 9 ]       current 2
///               ↑
/// ```
///
/// A field with several values, e.g. `{tag='a' tag='b'}`, has a cursor
/// per value, and its current entry is the smallest under any of them:
///
/// ```text
/// (tag,a)  [ 1 ][ 4 ][ 7 ][ 9 ]
///            ↑
/// (tag,b)  [ 2 ][¬4 ][ 8 ]          current min(1, 2) = 1
///            ↑
/// ```
///
/// As the line advances, it yields each id once, whichever lists have it.
/// Entries are deduplicated by `conj_id`, and a negated entry wins, since
/// `key ∉ {..}` fails if any assigned value is excluded:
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
/// A run of one skips the minimum: most fields have one value.
mod line {
    use super::{ConjunctionId, Cursor, PostingEntry};

    /// The smallest entry under any cursor, or `None` once every cursor is
    /// exhausted. Negated entries sort first within a `conj_id`, so it is
    /// the negation whenever any list has one.
    #[inline]
    pub(super) fn current(cursors: &[Cursor<'_>]) -> Option<PostingEntry> {
        match cursors {
            [one] => one.current().copied(),
            many => many.iter().filter_map(Cursor::current).min().copied(),
        }
    }

    /// Moves every list to its first entry with an id of at least
    /// `conj_id`, and returns the new current entry.
    #[inline]
    pub(super) fn skip_to(
        cursors: &mut [Cursor<'_>],
        conj_id: ConjunctionId,
    ) -> Option<PostingEntry> {
        if let [one] = cursors {
            one.seek(conj_id);
            return one.current().copied();
        }
        cursors.iter_mut().for_each(|c| c.seek(conj_id));
        current(cursors)
    }

    /// Moves every list past `conj_id`, so it is seen once, and returns the
    /// new current entry.
    #[inline]
    pub(super) fn advance_past(
        cursors: &mut [Cursor<'_>],
        conj_id: ConjunctionId,
    ) -> Option<PostingEntry> {
        if let [one] = cursors {
            one.step_past(conj_id);
            return one.current().copied();
        }
        cursors.iter_mut().for_each(|c| c.step_past(conj_id));
        current(cursors)
    }
}

/// A line's current entry, or [`PostingEntry::END`] once it is exhausted.
/// Entries order as the lines do (by `conj_id`, negated before positive), and
/// `END` after all of them, so sorting keys sorts lines. An entry is a single
/// `u32`, so each compare is one integer compare.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub(super) struct SortKey(PostingEntry);

/// As its entry: `4`, `¬4`, or `END` for an exhausted line.
impl fmt::Display for SortKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl SortKey {
    /// An exhausted line's key: [`PostingEntry::END`], after every real entry.
    const END: Self = Self(PostingEntry::END);

    /// The key for a line whose current entry is `entry`.
    #[inline]
    fn of(entry: Option<PostingEntry>) -> Self {
        entry.map_or(Self::END, Self)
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

    /// Whether the line is exhausted: its key is [`END`](Self::END).
    #[inline]
    fn is_exhausted(self) -> bool {
        self == Self::END
    }
}

/// One entry of [`MatchList`]'s order: a line's key and its run of
/// cursors, `cursors[start..end]`. A field with one value has a run of one.
/// `u32` bounds keep a slot at 12 bytes. `pub(super)` because `MatchIter`
/// hands the buffer between buckets.
#[derive(Debug, Clone, Copy)]
pub(super) struct Slot {
    key: SortKey,
    start: u32,
    end: u32,
}

/// Its line's key and its run of cursors: `¬4 cursors 0..2`. As the
/// debugger formatters show it.
impl fmt::Display for Slot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} cursors {}..{}", self.key, self.start, self.end)
    }
}

impl Slot {
    /// Where this line's cursors are in `cursors`.
    #[inline(always)]
    fn cursors(self) -> std::ops::Range<usize> {
        self.start as usize..self.end as usize
    }
}

/// [`MatchList`]'s order: one [`Slot`] per live line, kept sorted by key
/// once [`sort`](Self::sort) has run. Every operation that moves a slot is
/// here, so the sorted order has one owner; a slot's line moves through the
/// cursors `MatchList` passes in.
#[derive(Debug)]
struct Slots(Vec<Slot>);

impl Slots {
    fn with_capacity(lines: usize) -> Self {
        Self(Vec::with_capacity(lines))
    }

    /// Empties it, keeping its memory.
    fn clear(&mut self) {
        self.0.clear();
    }

    /// Adds a line's slot, unkeyed: until [`sort`](Self::sort), slots are
    /// in the order pushed and mustn't be read.
    fn push(&mut self, slot: Slot) {
        self.0.push(slot);
    }

    /// Keys each slot by its line's first entry in `cursors` and sorts
    /// them. Lines with no entries are dropped.
    fn sort(&mut self, cursors: &[Cursor<'_>]) {
        let Self(order) = self;
        for slot in order.iter_mut() {
            slot.key = SortKey::of(line::current(&cursors[slot.cursors()]));
        }
        order.sort_unstable_by_key(|s| s.key);
        self.drop_exhausted();
    }

    /// The current entry of the line in slot `i`, read from its key, or
    /// `None` past the end. While sorted, as `next` reads it, that's the
    /// line with the `i + 1`-th smallest entry: `entry(0)` is the smallest,
    /// `entry(j)` the `k`-th.
    #[inline]
    fn entry(&self, i: usize) -> Option<PostingEntry> {
        self.0.get(i).and_then(|s| s.key.entry())
    }

    /// Whether no exhausted line is left at the end, as [`sort`](Self::sort)
    /// and [`resettle`](Self::resettle) leave it: one left there means
    /// lines were pushed and not sorted.
    fn is_settled(&self) -> bool {
        self.0.last().is_none_or(|s| !s.key.is_exhausted())
    }

    /// Skips the line in slot `i` forward to its first entry with an id of
    /// at least `conj_id`, updating its key. The slots may be out of order
    /// after this; [`resettle`](Self::resettle) restores them.
    #[inline(always)]
    fn skip_to(
        &mut self,
        i: usize,
        conj_id: ConjunctionId,
        cursors: &mut [Cursor<'_>],
    ) {
        let slot = &mut self.0[i];
        // Already there: leave the line, and a merged one's minimum, alone.
        if slot.key.0.conj_id() >= conj_id {
            return;
        }
        slot.key =
            SortKey::of(line::skip_to(&mut cursors[slot.cursors()], conj_id));
    }

    /// Advances every line parked on `conj_id`, so no line yields it again,
    /// and returns how many there were. `conj_id` must be the smallest id
    /// in play, so those lines are a prefix.
    #[inline(always)]
    fn step_off(
        &mut self,
        conj_id: ConjunctionId,
        cursors: &mut [Cursor<'_>],
    ) -> usize {
        // The keys say which lines are parked on `conj_id` without reading
        // the lines, and those lines come first, so stop at the first other.
        let mut m = 0;
        for slot in self.0.iter_mut() {
            if !slot.key.is_on(conj_id) {
                break;
            }
            let run = &mut cursors[slot.cursors()];
            slot.key = SortKey::of(line::advance_past(run, conj_id));
            m += 1;
        }
        m
    }

    /// Restores the order after the lines in the first `m` slots advanced.
    ///
    /// Each step advances only a prefix (the lines skipped forward, or the
    /// lines stepped off the smallest id) and only forward, so the slots
    /// from `m` on are still sorted. Each advanced line is then shifted
    /// right into that sorted suffix: about one compare per line when the
    /// lines advance together, rather than a sort over all of them.
    ///
    /// This and the other helpers `next` calls are `#[inline(always)]`:
    /// with `Slot` a struct, LLVM's own choice measured ~4% slower on
    /// `skewed`.
    ///
    // TODO(#23): with 50+ lines, a heap or loser tree behind the first
    // `j + 1` would bound this at O(m log n).
    #[inline(always)]
    fn resettle(&mut self, m: usize) {
        let Self(order) = self;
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
        debug_assert!(self.0.is_sorted_by_key(|s| s.key));
    }

    /// Exhausted lines sort last and never come back, so later steps can
    /// skip them.
    #[inline(always)]
    fn drop_exhausted(&mut self) {
        let Self(order) = self;
        while order.last().is_some_and(|s| s.key.is_exhausted()) {
            order.pop();
        }
    }

    /// How many live lines it has.
    #[cfg(test)]
    fn len(&self) -> usize {
        self.0.len()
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
///
/// One `MatchList` scans every bucket of a query in turn, refilled in place
/// so its buffers are allocated once: `clear` it for the next bucket,
/// `push_line` each field's lists, then `sort` it before reading. Between `clear` and `sort` its
/// slots are unsorted and unkeyed, and it must not be read.
///
/// With `{city='NYC', tag='a', tag='b'}` in bucket 0, before `sort`:
///
/// ```text
/// cursors: [ (city,NYC) | (tag,a)  (tag,b) | zero ]
/// order:   [ 0..1       | 1..3             | 3..4 ]   one slot per line
/// ```
///
/// A field with several values takes several cursors but one slot, so it
/// counts once toward `k`.
#[derive(Debug)]
pub struct MatchList<'a> {
    /// Index of the `k`-th line (`k - 1`). A candidate needs lines `0..=j`. k
    /// is the bucket's size: how many lines a conjunction must be on.
    j: usize,
    /// Every line's cursors, a run per line, in the order given. They stay
    /// put; `order` is what gets sorted.
    cursors: Vec<Cursor<'a>>,

    /// One slot per live line, kept sorted by key. Ordering took most of a
    /// query's time on `benches/index.rs` when it moved whole lines, or
    /// compared them through their indices.
    ///
    /// Integer keys make each compare a single instruction and each move 12
    /// bytes. A key is refreshed only when its line moves, and exhausted
    /// lines are dropped from the end.
    order: Slots,
}

impl<'a> MatchList<'a> {
    /// An empty list with room for `lines` lines over `cursors` posting
    /// lists in all, so refilling it for each bucket allocates nothing.
    /// It yields nothing until it is filled and sorted.
    pub(super) fn with_capacity(lines: usize, cursors: usize) -> Self {
        Self {
            j: 0,
            cursors: Vec::with_capacity(cursors),
            order: Slots::with_capacity(lines),
        }
    }

    /// Empties the list, keeping its memory, to scan bucket `k`: `k` is the
    /// size of the bucket, not a result count.
    pub(super) fn clear(&mut self, k: usize) {
        // A conjunction id is yielded if and only if it is on at least `k`
        // lines and none of them is negated on it. `k = 0` also needs one
        // line: bucket 0 comes with an always-satisfied line from
        // `MatchIter::start_bucket`.
        self.j = k.saturating_sub(1);
        self.cursors.clear();
        self.order.clear();
    }

    /// Adds a line over `lists`, one field's posting lists in this bucket.
    /// Adds nothing if there are none.
    pub(super) fn push_line(
        &mut self,
        lists: impl IntoIterator<Item = &'a [PostingEntry]>,
    ) {
        let start = self.cursors.len();
        self.cursors.extend(lists.into_iter().map(Cursor::new));
        let end = self.cursors.len();
        if end > start {
            // A query has a cursor per key-value it gives, far below 2³².
            let narrow =
                |n: usize| u32::try_from(n).expect("under 2³² cursors");
            self.order.push(Slot {
                key: SortKey::END,
                start: narrow(start),
                end: narrow(end),
            });
        }
    }

    /// Keys each line by its first entry and sorts them, after the last
    /// [`push_line`](Self::push_line). Lines with no entries are dropped.
    pub(super) fn sort(&mut self) {
        self.order.sort(&self.cursors);
    }

    /// Number of live match lines, not number of matches. Test-only, and
    /// here rather than in a `tests` module because `index`'s tests use it
    /// and only this module can read `order`.
    #[cfg(test)]
    pub fn size(&self) -> usize {
        self.order.len()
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
    /// So `entry(0)` is the smallest id still in play and `entry(j)` is the
    /// `k`-th smallest. Fewer than `k` lines can be on anything smaller than
    /// `entry(j)`'s id, `conj_j`, so it is the next candidate. Each step is one
    /// of:
    ///
    /// 1. **`entry(0)` is behind `conj_j`:** ids below `conj_j` can't reach
    ///    `k` lines, so skip lines `0..=j` forward to `conj_j`.
    /// 2. **`entry(0)` is on `conj_j` and negated:** `k` lines are on it, but
    ///    one excludes it (`key ∉ {..}`), so step every line off it.
    /// 3. **`entry(0)` is on `conj_j` and positive:** lines `0..=j` all hold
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
    /// order          entry(0) entry(j) step
    /// A1  B3  C5        1       3      1: skip A to 3
    /// A3  B3  C5        3       3      3: match 3, step A and B off it
    /// B¬5 A5  C5       ¬5       5      2: step all off 5
    /// (all exhausted)                  entry(j) is None: done
    /// ```
    ///
    /// Yields `3`. `5` is on three lines but `B` excludes it.
    ///
    /// Cursors only advance, so each posting entry is passed at most once
    /// over the whole iteration.
    fn next(&mut self) -> Option<Self::Item> {
        // `sort` and `resettle` drop exhausted lines, so one left at the end
        // means lines were pushed and not sorted.
        debug_assert!(self.order.is_settled());
        // Lines are kept in order, so the candidate is the `k`-th smallest
        // entry. Running out of lines before `j` ends the bucket.
        //
        //
        while let Some(entry_j) = self.order.entry(self.j) {
            let conj_j: ConjunctionId = entry_j.conj_id();
            let first = self.order.entry(0)?;

            // Are lines `0..=j`, the first `k`, all on the same conjunction?
            if first.conj_id() == conj_j {
                // `k` fields hit `conj_j`. Whether or not it matches, step
                // every line parked on it off it, not just the first `k`, or
                // the surplus would yield it again.
                let m = self.order.step_off(conj_j, &mut self.cursors);
                self.order.resettle(m);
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
                    self.order.skip_to(i, conj_j, &mut self.cursors);
                }
                self.order.resettle(self.j + 1);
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

    /// A one-value line over `entries`, leaked so it outlives the test's
    /// `MatchList`.
    fn line(entries: PostingList) -> Vec<&'static [PostingEntry]> {
        vec![entries.leak()]
    }

    /// A line merging several values' lists.
    fn merged<'a>(lists: &[&'a [PostingEntry]]) -> Vec<&'a [PostingEntry]> {
        lists.to_vec()
    }

    /// The `MatchList` for bucket `k` over `lines`, each a field's lists.
    fn list<'a>(
        k: usize,
        lines: Vec<Vec<&'a [PostingEntry]>>,
    ) -> MatchList<'a> {
        let mut m = MatchList::with_capacity(0, 0);
        m.clear(k);
        for l in lines {
            m.push_line(l);
        }
        m.sort();
        m
    }

    /// Cursors over `lists`, to move as one line.
    fn cursors<'a>(lists: &[&'a [PostingEntry]]) -> Vec<Cursor<'a>> {
        lists.iter().map(|l| Cursor::new(l)).collect()
    }

    #[test]
    fn cursors_and_slots_display_as_the_debugger_shows_them() {
        let list = [PostingEntry::new(1, false), PostingEntry::new(4, true)];
        let mut cursor = Cursor::new(&list);
        assert_eq!(cursor.to_string(), "1 at 0/2");
        cursor.seek(4);
        assert_eq!(cursor.to_string(), "¬4 at 1/2");
        cursor.seek(5);
        assert_eq!(cursor.to_string(), "END at 2/2");

        let slot = Slot {
            key: SortKey::of(Some(PostingEntry::new(4, true))),
            start: 0,
            end: 2,
        };
        assert_eq!(slot.to_string(), "¬4 cursors 0..2");
        let slot = Slot {
            key: SortKey::END,
            start: 2,
            end: 3,
        };
        assert_eq!(slot.to_string(), "END cursors 2..3");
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

    /// The worked example in the docs on `line`: `tag='a'` and `tag='b'`
    /// merged into one line.
    #[test]
    fn match_line_doc_example() {
        let e = PostingEntry::new;
        let a = vec![e(1, false), e(4, false), e(7, false), e(9, false)];
        let b = vec![e(2, false), e(4, true), e(8, false)];
        let m = &mut cursors(&[&a, &b])[..];

        assert_eq!(line::current(m), Some(e(1, false)));
        assert_eq!(line::advance_past(m, 1), Some(e(2, false)));
        assert_eq!(
            line::advance_past(m, 2),
            Some(e(4, true)),
            "the negation wins"
        );
        assert_eq!(
            line::advance_past(m, 4),
            Some(e(7, false)),
            "4 is seen once"
        );
        assert_eq!(line::skip_to(m, 9), Some(e(9, false)));
        assert_eq!(line::advance_past(m, 9), None);
    }

    /// The worked example in the docs on `MatchList::next`.
    #[test]
    fn next_doc_example() {
        let e = PostingEntry::new;
        let m = list(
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
        let mut m = list(0, vec![]);
        m.next();
        assert_eq!(m.next(), None);
    }

    #[test]
    fn next_returns_none_for_k_equal_two() {
        let mut m = list(2, vec![line(vec![PostingEntry::new(0, false)])]);
        assert_eq!(m.next(), None);
    }

    #[test]
    fn next_returns_conj_id_for_single_element() {
        let conj_id = 42;

        let mut m =
            list(1, vec![line(vec![PostingEntry::new(conj_id, false)])]);
        assert_eq!(m.next(), Some(conj_id));
    }

    #[test]
    fn next_returns_some_after_skip_matching_entries() {
        let conj_id = 42;

        let mut m = list(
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

        let mut m = list(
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

        let mut m = list(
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

        let mut m = list(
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
        let mut m = list(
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

        let m = list(1, vec![merged(&[&a, &b])]);

        assert_eq!(m.collect::<Vec<_>>(), vec![1, 2, 3, 4]);
    }

    /// `key ∉ {..}` fails if any assigned value is excluded, so a negated
    /// entry in one list knocks out the positive one in another.
    #[test]
    fn merged_line_negation_wins() {
        let a: PostingList =
            vec![PostingEntry::new(1, false), PostingEntry::new(2, false)];
        let b: PostingList = vec![PostingEntry::new(1, true)];

        let m = list(1, vec![merged(&[&a, &b])]);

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
            let (ca, cb) = (cursors(&la), cursors(&lb));
            let expected = |e: Option<PostingEntry>| (e.is_none(), e);
            prop_assert_eq!(
                SortKey::of(line::current(&ca)).cmp(&SortKey::of(line::current(&cb))),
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

            let m = list(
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

        /// The same with fields of 1-3 values: a field is on an id if any
        /// of its lists is, and excludes it if any of them excludes it. It
        /// counts once toward `k` however many of its lists hold the id.
        #[test]
        fn next_with_merged_lines_matches_brute_force(
            k in 0usize..5,
            fields in prop::collection::vec(
                prop::collection::vec(
                    prop::collection::btree_map(0usize..30, prop::bool::weighted(0.2), 0..15),
                    1..4,
                ),
                0..6,
            ),
        ) {
            let mut expected = Vec::new();
            for id in 0..30 {
                let on: Vec<bool> = fields
                    .iter()
                    .filter_map(|lists| {
                        let hits: Vec<bool> =
                            lists.iter().filter_map(|l| l.get(&id).copied()).collect();
                        (!hits.is_empty()).then(|| hits.contains(&true))
                    })
                    .collect();
                if on.len() >= k.max(1) && !on.contains(&true) {
                    expected.push(id);
                }
            }

            let postings: Vec<Vec<PostingList>> = fields
                .iter()
                .map(|lists| {
                    lists
                        .iter()
                        .map(|l| l.iter().map(|(&id, &n)| PostingEntry::new(id, n)).collect())
                        .collect()
                })
                .collect();
            let m = list(
                k,
                postings
                    .iter()
                    .map(|lists| lists.iter().map(Vec::as_slice).collect())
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

        let m = list(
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
