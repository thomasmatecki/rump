//! Posting lists: the per-(key, value) storage of the index.

use std::fmt;

/// Assigned sequentially on insert, which is what keeps every posting list
/// sorted without re-sorting.
pub type ConjunctionId = usize;

/// A negated entry comes from a `∉` term. Landing on it disqualifies the
/// conjunction instead of counting toward `k`.
///
/// Packed into a `u32` (#11): the id in the high 31 bits, and the low bit 0
/// for a negated entry, 1 for a positive one. Plain integer order is then the
/// order the match algorithm relies on: by `conj_id`, negated entries
/// *before* positive ones, so after sorting a negated entry for a
/// conjunction is always at the front of the lines parked on it. Four bytes
/// instead of sixteen fits four times as many entries in a cache line.
///
/// The packing stays inside this type: read entries through
/// [`conj_id`](Self::conj_id) and [`is_negated`](Self::is_negated).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PostingEntry(u32);

impl PostingEntry {
    /// The largest id an entry can hold. One below the 31-bit maximum, so no
    /// real entry packs to `END`, the exhausted-line marker.
    pub const MAX_CONJ_ID: ConjunctionId = (u32::MAX >> 1) as usize - 1;

    /// Sorts after every real entry; marks an exhausted line.
    pub(super) const END: Self = Self(u32::MAX);

    /// Panics if `conj_id` is over [`MAX_CONJ_ID`](Self::MAX_CONJ_ID).
    pub fn new(conj_id: ConjunctionId, negated: bool) -> Self {
        assert!(
            conj_id <= Self::MAX_CONJ_ID,
            "conjunction id {conj_id} is over {}",
            Self::MAX_CONJ_ID
        );
        Self(((conj_id as u32) << 1) | u32::from(!negated))
    }

    #[inline]
    pub fn conj_id(self) -> ConjunctionId {
        (self.0 >> 1) as ConjunctionId
    }

    #[inline]
    pub fn is_negated(self) -> bool {
        self.0 & 1 == 0
    }
}

const _: () = assert!(size_of::<PostingEntry>() == 4);

/// As the fields it packs, e.g. `PostingEntry { conj_id: 3, negated: true }`.
impl fmt::Debug for PostingEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PostingEntry")
            .field("conj_id", &self.conj_id())
            .field("negated", &self.is_negated())
            .finish()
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

    #[test]
    fn posting_entry_round_trips_its_fields() {
        for (id, negated) in [
            (0, false),
            (0, true),
            (7, true),
            (PostingEntry::MAX_CONJ_ID, false),
        ] {
            let e = PostingEntry::new(id, negated);
            assert_eq!((e.conj_id(), e.is_negated()), (id, negated));
        }
    }

    #[test]
    fn end_sorts_after_every_entry() {
        assert!(
            PostingEntry::new(PostingEntry::MAX_CONJ_ID, false)
                < PostingEntry::END
        );
    }

    #[test]
    #[should_panic(expected = "is over")]
    fn new_rejects_ids_over_the_limit() {
        PostingEntry::new(PostingEntry::MAX_CONJ_ID + 1, false);
    }
}
