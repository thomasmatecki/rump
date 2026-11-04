//! Query-time k-way merge over posting lists.

use std::ops::{Index, IndexMut};
use std::rc::Rc;

use super::posting::{ConjunctionId, PostingEntry, PostingList};

/// A position in one posting list.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Cursor {
    pos: usize,
    postings: Rc<PostingList>,
}

impl Cursor {
    fn new(postings: Rc<PostingList>) -> Self {
        Self { pos: 0, postings }
    }

    #[inline]
    fn current(&self) -> Option<&PostingEntry> {
        self.postings.get(self.pos)
    }

    #[inline]
    fn step_past(&mut self, conj_id: ConjunctionId) {
        while self.current().is_some_and(|e| e.conj_id == conj_id) {
            self.pos += 1;
        }
    }

    /// Moves to the first entry with `conj_id >= target`, or to EOL. A
    /// galloping search: probe 1, 2, 4, … entries ahead until one reaches
    /// `target`, then binary-search the last gap. A skip of `d` entries costs
    /// O(log d), so the short skips of lines advancing together stay cheap.
    ///
    /// Within a `conj_id` the negated entry sorts first, so that is where a
    /// seek onto it lands.
    fn seek(&mut self, target: ConjunctionId) {
        let rest = &self.postings[self.pos..];
        let mut hi = 1;
        while hi < rest.len() && rest[hi].conj_id < target {
            hi *= 2;
        }
        // `rest[lo]` is below `target` (or `lo` is 0) and `rest[hi]`, if any,
        // is not, so the answer lies in `lo..=hi`.
        let lo = hi / 2;
        let hi = hi.min(rest.len());
        self.pos += lo + rest[lo..hi].partition_point(|e| e.conj_id < target);
    }
}

/// A cursor over the posting lists of one key. Lines order by the entry under
/// the cursor, with exhausted lines last, so sorting a `Vec<MatchLine>` brings
/// the smallest live `conj_id` to the front.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchLine {
    first: Cursor,
    /// The key's other values' lists; empty, and unallocated, for one list.
    rest: Vec<Cursor>,
    /// The smallest entry under any cursor, or `None` at EOL. Cached because
    /// sorting the lines reads it on every comparison.
    head: Option<PostingEntry>,
}

impl MatchLine {
    pub fn new(postings: Rc<PostingList>) -> Self {
        Self::with_cursors(Cursor::new(postings), Vec::new())
    }

    /// Merges the posting lists of several values of the *same* key into one
    /// line, so the key counts once toward `k` however many values the
    /// assignment has for it. The lists are merged as the line advances, not
    /// copied. Entries are deduplicated by `conj_id`; a negated entry wins,
    /// since `key ∉ {..}` fails if any assigned value is excluded.
    ///
    /// Panics if `lists` is empty.
    pub fn merged(lists: &[&Rc<PostingList>]) -> Self {
        let (first, rest) = lists.split_first().expect("at least one list");
        Self::with_cursors(
            Cursor::new(Rc::clone(first)),
            rest.iter().map(|l| Cursor::new(Rc::clone(l))).collect(),
        )
    }

    fn with_cursors(first: Cursor, rest: Vec<Cursor>) -> Self {
        let mut line = Self {
            first,
            rest,
            head: None,
        };
        line.head = line.min_entry();
        line
    }

    fn cursors_mut(&mut self) -> impl Iterator<Item = &mut Cursor> {
        std::iter::once(&mut self.first).chain(self.rest.iter_mut())
    }

    /// Negated entries sort first within a `conj_id`, so the minimum is the
    /// negation whenever any list has one.
    fn min_entry(&self) -> Option<PostingEntry> {
        std::iter::once(&self.first)
            .chain(&self.rest)
            .filter_map(Cursor::current)
            .min()
            .cloned()
    }

    /// Returns the current entry at the cursor, or None if we've reached the
    /// end of the postings (EOL).
    #[inline]
    fn current(&self) -> Option<&PostingEntry> {
        self.head.as_ref()
    }

    /// Moves every list to its first entry with `conj_id >= target`.
    fn skip_to(&mut self, target: ConjunctionId) {
        if self.head.as_ref().is_none_or(|e| e.conj_id >= target) {
            return;
        }
        for cursor in self.cursors_mut() {
            cursor.seek(target);
        }
        self.head = self.min_entry();
    }

    /// Moves every list past the current `conj_id`, so it is seen once.
    #[inline]
    fn advance(&mut self) -> Option<&PostingEntry> {
        if let Some(conj_id) = self.head.as_ref().map(|e| e.conj_id) {
            for cursor in self.cursors_mut() {
                cursor.step_past(conj_id);
            }
            self.head = self.min_entry();
        }
        self.current()
    }
}

impl Ord for MatchLine {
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

impl PartialOrd for MatchLine {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
/// Matchlist is the fundamental data structure for the conjunction algorithm.
/// It is an iterator over conjunction ids that match a given assignment.
///
/// Scans one size bucket. It yields a `conj_id` that sits on at least `k`
/// lines and on no negated entry. It is single-pass: cursors only advance.
#[derive(Debug)]
pub struct MatchList {
    /// Index of the `k`-th line (`k - 1`). A candidate needs lines `0..=j`.
    j: usize,
    v: Vec<MatchLine>,
}

impl MatchList {
    /// `k` is the size of the bucket being scanned, not a result count.
    pub fn new(k: usize, v: Vec<MatchLine>) -> Self {
        // `k` Is is the number of matches needed to satisfy the assignment. The
        // match list will return a conjunction id if and only if it is present
        // in at least k of the match lines and the operations is not negated.
        // k=0 also needs one line: bucket 0 comes with an always-satisfied
        // line from `ConjunctionIndex::match_lists_for`.
        let j = k.saturating_sub(1);
        Self { j, v }
    }

    #[inline]
    fn line(&self, i: usize) -> Option<&PostingEntry> {
        self.v.get(i).and_then(|line| line.current())
    }

    /// Skips entries in the match line at index `i` until we find an entry with
    /// `conj_id >= conj_id`
    #[inline]
    fn skip_to(&mut self, i: usize, conj_id: ConjunctionId) {
        self.v[i].skip_to(conj_id);
    }

    /// Advances every line parked on `conj_id`, so no line yields it again.
    #[inline]
    fn step_off(&mut self, conj_id: ConjunctionId) {
        for entry in self.v.iter_mut() {
            if entry.current().is_some_and(|e| e.conj_id == conj_id) {
                // Every entry with conj_id == conj_id should be skipped
                entry.advance();
            }
        }
    }

    /// Number of match lines, not number of matches.
    pub fn size(&self) -> usize {
        self.v.len()
    }
}

impl Index<usize> for MatchList {
    type Output = MatchLine;

    fn index(&self, index: usize) -> &Self::Output {
        &self.v[index]
    }
}

impl IndexMut<usize> for MatchList {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.v[index]
    }
}

impl Iterator for MatchList {
    type Item = ConjunctionId;
    /// The meat and potatoes. This is where we find the next matching
    /// conjunction id, if any.
    fn next(&mut self) -> Option<Self::Item> {
        // Elements of v must be sorted by conj_id. We sort v by the conj_id at
        // the current cursor of each posting list...
        //
        // TODO(#7): The loop only needs `v[j]` to be the (j+1)-th smallest
        // line, `v[..=j]` the smallest j+1, and `v[0]` the minimum:
        // `select_nth_unstable(j)` plus swapping the minimum of `v[..=j]` into
        // slot 0. A binary search over `v` would need the full sort; searches
        // within one line's posting list (`Cursor::seek`) don't.
        self.v.sort();
        // ... posting lists with a cursor at EOL will be sorted to the end of
        // v, so we can ignore them. As long as the k'th posting list has not
        // reached EOL, we have a potential match...
        while let Some(conj_j) = self.line(self.j).map(|e| e.conj_id) {
            let PostingEntry {
                conj_id: conj_0,
                negated: negated_0,
            } = self.line(0)?;
            // ... if the conj_id at the cursor of the first posting list
            // matches conj_j, then we have k conjunctions with matching
            // conj_id...
            if *conj_0 == conj_j {
                // ... the sort puts the posting list with negative comparison
                // result at the front of v, so if line 0 is negated, then
                // conj_j does not match the assignment.
                if *negated_0 {
                    // conj_j is not a match, step each posting list that is
                    // currently on an entry with conj_j to the next entry and
                    // continue searching for a match.
                    self.step_off(conj_j);
                } else {
                    // conj_j is a match, advance every posting list parked on
                    // conj_j (not just the first k, or the surplus would yield
                    // conj_j again) and return conj_j.
                    self.step_off(conj_j);

                    return Some(conj_j);
                }
            } else {
                // conj_j is not equal to conj_0, so we need to advance each
                // posting list with conj_id < conj_j to conj_j.
                for i in 0..=self.j {
                    self.skip_to(i, conj_j);
                }
            }
            // Keep v sorted.
            self.v.sort();
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use test_case::test_case;

    use super::*;

    /// Entries for ids 1, 3, 3 (negated first), 5, 7, 9, 11.
    fn cursor() -> Cursor {
        Cursor::new(Rc::new(vec![
            PostingEntry::new(1, false),
            PostingEntry::new(3, true),
            PostingEntry::new(3, false),
            PostingEntry::new(5, false),
            PostingEntry::new(7, false),
            PostingEntry::new(9, false),
            PostingEntry::new(11, false),
        ]))
    }

    #[test_case(0, 0 ; "before first")]
    #[test_case(1, 0 ; "on current")]
    #[test_case(2, 1 ; "one ahead")]
    #[test_case(3, 1 ; "lands on negated entry")]
    #[test_case(4, 3 ; "between entries")]
    #[test_case(11, 6 ; "on last")]
    #[test_case(12, 7 ; "past end")]
    fn cursor_seek_lands_on_first_entry_at_or_after_target(
        target: ConjunctionId,
        expected: usize,
    ) {
        let mut c = cursor();
        c.seek(target);
        assert_eq!(c.pos, expected);
    }

    #[test]
    fn cursor_seek_from_mid_list_and_at_eol() {
        let mut c = cursor();
        c.pos = 3;
        c.seek(10);
        assert_eq!(c.pos, 6);
        c.seek(100);
        assert_eq!(c.pos, 7);
        c.seek(200);
        assert_eq!(c.pos, 7);
    }

    proptest! {
        /// Galloping lands where a linear scan would.
        #[test]
        fn cursor_seek_matches_linear_scan(
            ids in prop::collection::btree_set(0usize..200, 0..64),
            start in 0usize..64,
            target in 0usize..220,
        ) {
            let postings: PostingList =
                ids.into_iter().map(|id| PostingEntry::new(id, false)).collect();
            let start = start.min(postings.len());
            let expected = start
                + postings[start..].iter().take_while(|e| e.conj_id < target).count();

            let mut c = Cursor::new(Rc::new(postings));
            c.pos = start;
            c.seek(target);
            prop_assert_eq!(c.pos, expected);
        }
    }

    #[test]
    fn next_returns_none_for_empty_match_list() {
        let mut m = MatchList::new(0, vec![]);
        m.next();
        assert_eq!(m.next(), None);
    }

    #[test]
    fn next_returns_none_for_k_equal_two() {
        let mut m = MatchList::new(
            2,
            vec![MatchLine::new(Rc::new(vec![PostingEntry::new(0, false)]))],
        );
        assert_eq!(m.next(), None);
    }

    #[test]
    fn next_returns_conj_id_for_single_element() {
        let conj_id = 42;

        let mut m = MatchList::new(
            1,
            vec![MatchLine::new(Rc::new(vec![PostingEntry::new(
                conj_id, false,
            )]))],
        );
        assert_eq!(m.next(), Some(conj_id));
    }

    #[test]
    fn next_returns_some_after_skip_matching_entries() {
        let conj_id = 42;

        let mut m = MatchList::new(
            2,
            vec![
                MatchLine::new(Rc::new(vec![
                    PostingEntry::new(41, false),
                    PostingEntry::new(conj_id, false),
                ])),
                MatchLine::new(Rc::new(vec![PostingEntry::new(
                    conj_id, false,
                )])),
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
                MatchLine::new(Rc::new(vec![
                    PostingEntry::new(conj_id0, false),
                    PostingEntry::new(conj_id1, false),
                ])),
                MatchLine::new(Rc::new(vec![
                    PostingEntry::new(conj_id0, false),
                    PostingEntry::new(conj_id1, false),
                ])),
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
                MatchLine::new(Rc::new(vec![
                    PostingEntry::new(conj_id0, false),
                    PostingEntry::new(conj_id1, false),
                ])),
                MatchLine::new(Rc::new(vec![
                    PostingEntry::new(conj_id0, false),
                    PostingEntry::new(conj_id1, false),
                ])),
                MatchLine::new(Rc::new(vec![
                    PostingEntry::new(conj_id1, false),
                    PostingEntry::new(conj_id2, false),
                ])),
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
                MatchLine::new(Rc::new(vec![
                    PostingEntry::new(41, false),
                    PostingEntry::new(conj_id, false),
                ])),
                MatchLine::new(Rc::new(vec![PostingEntry::new(
                    conj_id, false,
                )])),
            ],
        );

        assert_eq!(m.next(), None);
    }

    #[test]
    fn next_skips_conj_id_with_negated_entry() {
        let mut m = MatchList::new(
            1,
            vec![
                MatchLine::new(Rc::new(vec![
                    PostingEntry::new(1, false),
                    PostingEntry::new(2, false),
                ])),
                MatchLine::new(Rc::new(vec![PostingEntry::new(1, true)])),
            ],
        );
        assert_eq!(m.next(), Some(2));
        assert_eq!(m.next(), None);
    }

    #[test]
    fn merged_line_yields_each_conj_id_once_in_order() {
        let a = Rc::new(vec![
            PostingEntry::new(1, false),
            PostingEntry::new(3, false),
        ]);
        let b = Rc::new(vec![
            PostingEntry::new(1, false),
            PostingEntry::new(2, false),
            PostingEntry::new(4, false),
        ]);

        let m = MatchList::new(1, vec![MatchLine::merged(&[&a, &b])]);

        assert_eq!(m.collect::<Vec<_>>(), vec![1, 2, 3, 4]);
    }

    /// `key ∉ {..}` fails if any assigned value is excluded, so a negated
    /// entry in one list knocks out the positive one in another.
    #[test]
    fn merged_line_negation_wins() {
        let a = Rc::new(vec![
            PostingEntry::new(1, false),
            PostingEntry::new(2, false),
        ]);
        let b = Rc::new(vec![PostingEntry::new(1, true)]);

        let m = MatchList::new(1, vec![MatchLine::merged(&[&a, &b])]);

        assert_eq!(m.collect::<Vec<_>>(), vec![2]);
    }

    /// A match advances every line parked on the id, not just the first k.
    /// With k=1 and two lines on conj 42, the surplus line must not re-fire.
    #[test]
    fn next_yields_each_conj_id_at_most_once() {
        let conj_id = 42;

        let m = MatchList::new(
            1,
            vec![
                MatchLine::new(Rc::new(vec![PostingEntry::new(
                    conj_id, false,
                )])),
                MatchLine::new(Rc::new(vec![PostingEntry::new(
                    conj_id, false,
                )])),
            ],
        );

        let ids: Vec<ConjunctionId> = m.collect();
        assert_eq!(ids, vec![conj_id]);
    }
}
