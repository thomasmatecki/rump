//! Query-time k-way merge over posting lists.

use std::ops::{Index, IndexMut};
use std::rc::Rc;

use super::posting::{ConjunctionId, PostingEntry, PostingList};

/// A cursor over one posting list. Lines order by the entry under the
/// cursor, with exhausted lines last, so sorting a `Vec<MatchLine>` brings the
/// smallest live `conj_id` to the front.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchLine {
    cursor: usize,
    postings: Rc<PostingList>,
}

impl MatchLine {
    pub fn new(postings: Rc<PostingList>) -> Self {
        Self {
            cursor: 0,
            postings,
        }
    }

    /// Merges the posting lists of several values of the *same* key into one
    /// line, so the key counts once toward `k` however many values the
    /// assignment has for it. Entries are deduplicated by `conj_id`; a negated
    /// entry wins, since `key ∉ {..}` fails if any assigned value is excluded.
    pub fn merged(lists: &[&Rc<PostingList>]) -> Self {
        let mut postings: PostingList =
            lists.iter().flat_map(|l| l.iter().cloned()).collect();
        // Negated entries sort first within a `conj_id`, so keeping the first
        // of each run keeps the negation.
        postings.sort();
        postings.dedup_by_key(|e| e.conj_id);
        Self::new(Rc::new(postings))
    }
    /// Returns the current entry at the cursor, or None if we've reached the
    /// end of the postings (EOL).
    #[inline]
    fn current(&self) -> Option<&PostingEntry> {
        self.postings.get(self.cursor)
    }

    #[inline]
    fn advance(&mut self) -> Option<&PostingEntry> {
        self.cursor += 1;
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
        // TODO(#1): `saturating_sub` collapses k=0 into k=1, so a
        // zero-size (all-negative) conjunction is treated as needing one
        // positive line. k=0 should instead mean "matches unless a negative
        // posting knocks it out", which an empty `v` cannot express today.  See
        // the TODOs on `Conjunction::size` and `match_lists_for`.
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
        // TODO(#6): This can be optimized by doing a binary search instead of linear scan
        let line = &mut self.v[i];

        while let Some(entry) = line.current() {
            if entry.conj_id < conj_id {
                line.advance();
            } else {
                break;
            }
        }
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
        // TODO(#7): This does not need a full sort of the posting lists, but only a
        // partition; see select_nth_unstable. If we need a binary search
        // anywhere though, THIS WON'T work (TBD).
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
    use super::*;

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
