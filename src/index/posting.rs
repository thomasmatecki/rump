//! Posting lists: the per-(key, value) storage of the index.

use std::cmp::Ordering;

/// Assigned sequentially on insert, which is what keeps every posting list
/// sorted without re-sorting.
pub type ConjunctionId = usize;

/// A negated entry comes from a `∉` term. Landing on it disqualifies the
/// conjunction instead of counting toward `k`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostingEntry {
    pub(super) conj_id: ConjunctionId,
    pub(super) negated: bool,
}

impl PostingEntry {
    pub fn new(conj_id: ConjunctionId, negated: bool) -> Self {
        Self { conj_id, negated }
    }
}

impl Ord for PostingEntry {
    /// Orders by `conj_id`, then negated entries *before* positive ones. The
    /// match algorithm relies on this: after sorting, a negated entry for a
    /// conjunction is always at the front of the lines parked on it.
    fn cmp(&self, other: &Self) -> Ordering {
        self.conj_id
            .cmp(&other.conj_id)
            .then_with(|| other.negated.cmp(&self.negated))
    }
}

impl PartialOrd for PostingEntry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// Must stay sorted in [`PostingEntry`] order; [`MatchList`](super::match_list::MatchList)
/// relies on it.
pub type PostingList = Vec<PostingEntry>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn posting_entry_orders_negated_first_within_conj_id() {
        let mut entries = vec![
            PostingEntry::new(2, true),
            PostingEntry::new(1, false),
            PostingEntry::new(1, true),
        ];
        entries.sort();
        assert_eq!(
            entries,
            vec![
                PostingEntry::new(1, true),
                PostingEntry::new(1, false),
                PostingEntry::new(2, true),
            ]
        );
    }
}
