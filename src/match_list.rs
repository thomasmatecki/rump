use std::cmp::Ordering;
use std::fmt::Debug;
use std::ops::{Index, IndexMut};
use std::rc::Rc;

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum Value {
    String(String),
    Integer(i64),
    //    Float(f64),
    //    Boolean(bool),
}

// TODO: This should just be a boolean flag. Remove this altogether and just
// use a boolean flag in the PostingEntry struct.
#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum Operator {
    In,
    NotIn,
}

impl Ord for Operator {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Operator::In, Operator::NotIn) => Ordering::Greater,
            (Operator::NotIn, Operator::In) => Ordering::Less,
            _ => Ordering::Equal,
        }
    }
}

impl PartialOrd for Operator {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Value::String(s.to_string())
    }
}

impl From<i64> for Value {
    fn from(n: i64) -> Self {
        Value::Integer(n)
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub struct KeyValue {
    key: String,
    value: Value,
}

impl KeyValue {
    pub fn new(key: &str, value: Value) -> Self {
        Self {
            key: key.to_string(),
            value,
        }
    }
}

pub type Assignment = Vec<KeyValue>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Term {
    pub key: String,
    pub op: Operator,
    pub values: Vec<Value>,
}

impl Term {
    pub fn new(key: &str, op: Operator, values: Vec<Value>) -> Self {
        Self {
            key: key.to_string(),
            op,
            values: values.into_iter().collect(),
        }
    }

    pub fn negate(&self) -> Self {
        let op = match self.op {
            Operator::In => Operator::NotIn,
            Operator::NotIn => Operator::In,
        };
        Self {
            key: self.key.clone(),
            op,
            values: self.values.clone(),
        }
    }
}

pub type ConjunctionId = usize;

#[derive(Clone, PartialEq, Eq)]
pub struct PostingEntry {
    conj_id: ConjunctionId,
    op: Operator,
}

impl PostingEntry {
    pub fn new(conj_id: ConjunctionId, op: Operator) -> Self {
        Self { conj_id, op }
    }
}

impl Debug for PostingEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "PostingEntry {{ conj_id: {}, op: {:?} }}",
            self.conj_id, self.op
        )
    }
}

impl Ord for PostingEntry {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let ordering = self.conj_id.cmp(&other.conj_id);

        if let Ordering::Equal = ordering {
            self.op.cmp(&other.op)
        } else {
            ordering
        }
    }
}

impl PartialOrd for PostingEntry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

pub type PostingList = Vec<PostingEntry>;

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
#[derive(Debug)]
pub struct MatchList {
    k: usize,
    j: usize,
    v: Vec<MatchLine>,
}

impl MatchList {
    pub fn new(k: usize, v: Vec<MatchLine>) -> Self {
        let j = k.saturating_sub(1);
        Self { k, j, v }
    }

    #[inline]
    fn line(&self, i: usize) -> Option<&PostingEntry> {
        self.v.get(i).and_then(|line| line.current())
    }

    /// Skips entries in the match line at index `i` until we find an entry with
    /// `conj_id >= conj_id`
    #[inline]
    fn skip_to(&mut self, i: usize, conj_id: ConjunctionId) {
        // TODO: This can be optimized by doing a binary search instead of linear scan
        let line = &mut self.v[i];

        while let Some(entry) = line.current() {
            if entry.conj_id < conj_id {
                line.advance();
            } else {
                break;
            }
        }
    }

    #[inline]
    fn step_off(&mut self, conj_id: ConjunctionId) {
        for entry in self.v.iter_mut() {
            if entry.current().is_some_and(|e| e.conj_id == conj_id) {
                // Every entry with conj_id == conj_id should be skipped
                entry.advance();
            }
        }
    }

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
        // TODO: This does not need a full sort of the posting lists, but only a
        // partition; see select_nth_unstable. If we need a binary search
        // anywhere though, THIS WON'T work (TBD).
        self.v.sort();
        // ... posting lists with a cursor at EOL will be sorted to the end of
        // v, so we can ignore them. As long as the k'th posting list has not
        // reached EOL, we have a potential match...
        while let Some(conj_k) = self.line(self.j).map(|e| e.conj_id) {
            let PostingEntry {
                conj_id: conj_0,
                op: op_0,
            } = self.line(0)?;
            // ... if the conj_id at the cursor of the first posting list
            // matches conj_k, then we have k conjunctions with matching
            // conj_id...
            if *conj_0 == conj_k {
                // ... the sort puts the posting list with negative comparison
                // result at the front of v, so if op_0 is NotIn, then conj_k
                // does not match the assignment.
                if matches!(op_0, Operator::NotIn) {
                    // conj_k is not a match, step each posting list to the next
                    self.step_off(conj_k);
                } else {
                    // conj_k is a match, advance each posting list to the next
                    // entry and return conj_k.
                    for i in 0..self.k {
                        self[i].advance();
                    }
                    return Some(conj_k);
                }
            } else {
                // conj_k is not equal than conj_0, so we need to advance each
                // posting list with conj_id < conj_k to conj_k.
                for i in 0..self.k {
                    self.skip_to(i, conj_k);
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
            vec![MatchLine::new(Rc::new(vec![PostingEntry::new(
                0,
                Operator::In,
            )]))],
        );
        assert_eq!(m.next(), None);
    }

    #[test]
    fn next_returns_conj_id_for_single_element() {
        let conj_id = 42;

        let mut m = MatchList::new(
            1,
            vec![MatchLine::new(Rc::new(vec![PostingEntry::new(
                conj_id,
                Operator::In,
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
                    PostingEntry::new(41, Operator::In),
                    PostingEntry::new(conj_id, Operator::In),
                ])),
                MatchLine::new(Rc::new(vec![PostingEntry::new(
                    conj_id,
                    Operator::In,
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
                    PostingEntry::new(conj_id0, Operator::In),
                    PostingEntry::new(conj_id1, Operator::In),
                ])),
                MatchLine::new(Rc::new(vec![
                    PostingEntry::new(conj_id0, Operator::In),
                    PostingEntry::new(conj_id1, Operator::In),
                ])),
            ],
        );

        assert_eq!(m.next(), Some(conj_id0));
        assert_eq!(m.next(), Some(conj_id1));
        assert_eq!(m.next(), None);
    }

    #[test]
    fn next_returns_none_for_k_greater_than_len() {
        let conj_id = 42;

        let mut m = MatchList::new(
            3,
            vec![
                MatchLine::new(Rc::new(vec![
                    PostingEntry::new(41, Operator::In),
                    PostingEntry::new(conj_id, Operator::In),
                ])),
                MatchLine::new(Rc::new(vec![PostingEntry::new(
                    conj_id,
                    Operator::In,
                )])),
            ],
        );

        assert_eq!(m.next(), None);
    }
}
