//! Posting lists, and the keys the index stores them under: the
//! per-(key, value) storage of the index.

use std::fmt;

use hashbrown::Equivalent;

use super::Ordinal;
use crate::core::value::ValueRef;

/// Assigned sequentially on insert, which is what keeps every posting list
/// sorted without re-sorting.
pub type ConjunctionId = usize;

/// A ConjuctionId and a negated flag, packed into a single `u32`.
///
/// A negated entry comes from a `∉` term. Landing on it disqualifies the
/// conjunction instead of counting toward `k`.
///
/// Packed into a `u32` (#11): the id in the high 31 bits, and the low bit 0 for
/// a negated entry, 1 for a positive one. Plain integer order is then the order
/// the match algorithm relies on: by `conj_id`, negated entries *before*
/// positive ones, so after sorting a negated entry for a conjunction is always
/// at the front of the lines parked on it. Four bytes instead of sixteen fits
/// four times as many entries in a cache line.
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

/// The conjunction id, `¬`-prefixed when negated: `4`, `¬4`. `END`, the
/// exhausted-line marker, is `END`. As the debugger formatters show it
/// (`.vscode/lldb/rump_formatters.py`).
impl fmt::Display for PostingEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if *self == Self::END {
            f.write_str("END")
        } else if self.is_negated() {
            write!(f, "¬{}", self.conj_id())
        } else {
            write!(f, "{}", self.conj_id())
        }
    }
}

/// As the fields it packs, e.g. `PostingEntry { conj_id: 3, negated: true }`.
impl fmt::Debug for PostingEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PostingEntry")
            .field("conj_id", &self.conj_id())
            .field("negated", &self.is_negated())
            .finish()
    }
}

/// Must stay sorted in [`PostingEntry`] order;
/// [`MatchList`](super::match_list::MatchList) relies on it.
///
/// Pre-digital retrieval systems were literally card ledgers. In Mortimer
/// Taube's Uniterm system (early 1950s), you had one card per term, and when a
/// document came in you wrote its accession number onto the card of every term
/// that described it. That act was called posting the document to the term. The
/// card accumulated a column of numbers — the term's postings. Related systems
/// (Batten's optical-coincidence "peek-a-boo" cards) did the same thing by
/// punching a hole per document.
pub type PostingList = Vec<PostingEntry>;

/// The key of a posting list: a key-value, the ordinal of the `∈` terms
/// posted under it among those on their key, from 0, and the shift of a
/// range's block. `∉` terms post at ordinal 0; values post at shift 0.
///
/// `tag ∈ {a, b} ∧ tag ∈ {b, c}` posts its first term under `(tag, 0, a)`
/// and `(tag, 0, b)`, and its second under `(tag, 1, b)` and `(tag, 1, c)`.
/// A query matching `tag=b` gets a line from each, as the conjunction's
/// size, 2, requires.
///
/// A range posts each of its blocks (see [`blocks`](super::range::blocks)) as a
/// value: at shift 0 the integer itself, the same key as `field = v`, and
/// above it the block's prefix, so `age ∈ [16, 31]` is `(age, 0, 4, prefix of
/// 16)`.
///
/// The ordinal is part of the key, not an index into the entry, so an entry
/// stays small (56 B with a [`FieldId`](crate::core::schema::FieldId)
/// key) and the common case, a key no conjunction repeats, takes one lookup.
/// The ordinal is a `u16` so the shift fits beside a `FieldId` key without
/// growing the key past 32 bytes.
///
/// Hashes as its [`PostingKeyRef`]: the fields hash in the same order, and
/// an [`IndexValue`] as its [`IndexValueRef`].
#[derive(Debug, PartialEq, Eq, Hash)]
pub(super) struct PostingKey<K> {
    pub(super) key: K,
    pub(super) ordinal: Ordinal,
    pub(super) shift: u8,
    pub(super) value: IndexValue,
}

const _: () = assert!(size_of::<PostingKey<u32>>() == 32);

/// A borrowed [`PostingKey`], to look one up without copying its key or
/// value.
#[derive(Hash)]
pub(super) struct PostingKeyRef<'a, K> {
    pub(super) key: &'a K,
    pub(super) ordinal: Ordinal,
    pub(super) shift: u8,
    pub(super) value: IndexValueRef<'a>,
}

const _: () = assert!(size_of::<PostingKeyRef<'_, u32>>() == 32);

/// A value as the index keys it: a string, or an `i64` whatever the field's
/// type, which the index only compares and hashes:
///
/// | Field type | `I64` holds                                         |
/// |------------|-----------------------------------------------------|
/// | integer    | the integer                                         |
/// | boolean    | `0` or `1`                                          |
/// | decimal    | units of its scale: `12.5` on `decimal(2)` is `1250` |
/// | any range  | a block's prefix, at its shift                      |
///
/// Converted from a [`ValueRef`] once, where a value enters the index, so
/// the hot path passes this rather than the `ValueRef`.
///
/// Two variants fit in 16 bytes, the string's null pointer marking an
/// `I64`, so it's passed in two registers. [`ValueRef`]'s third variant
/// needs a tag of its own, which makes it 24 bytes, passed through memory:
/// with it in the hot path, building an index took 40% longer.
///
/// A boolean, or a decimal's units, can't meet an integer it equals,
/// because posting keys are per field and a field has one type: a space
/// rejects an `INSERT` or `MATCH` value of another type before it reaches
/// the index. Code that indexes without a space's schema must keep each
/// key's values to one type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum IndexValueRef<'a> {
    String(&'a str),
    I64(i64),
}

const _: () = assert!(size_of::<IndexValueRef<'_>>() == 16);

impl<'a> From<ValueRef<'a>> for IndexValueRef<'a> {
    #[inline(always)]
    fn from(value: ValueRef<'a>) -> Self {
        match value {
            ValueRef::String(s) => IndexValueRef::String(s),
            ValueRef::Integer(i) => IndexValueRef::I64(i),
            ValueRef::Boolean(b) => IndexValueRef::I64(i64::from(b)),
            // A space binds a decimal field's values to units of its scale
            // before they get here. Without one there's no scale: this
            // keeps equal decimals one key, for code that indexes so.
            ValueRef::Decimal(d) => IndexValueRef::I64(d.key().0),
        }
    }
}

impl IndexValueRef<'_> {
    /// The owned value, copying a string.
    pub(super) fn to_owned(self) -> IndexValue {
        match self {
            IndexValueRef::String(s) => IndexValue::String(s.to_string()),
            IndexValueRef::I64(i) => IndexValue::I64(i),
        }
    }
}

/// An owned [`IndexValueRef`], as a [`PostingKey`] stores it. Hashes as its
/// [`IndexValueRef`], so a probe finds it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum IndexValue {
    String(String),
    I64(i64),
}

impl IndexValue {
    #[inline]
    pub(super) fn as_ref(&self) -> IndexValueRef<'_> {
        match self {
            IndexValue::String(s) => IndexValueRef::String(s),
            IndexValue::I64(i) => IndexValueRef::I64(*i),
        }
    }
}

impl std::hash::Hash for IndexValue {
    #[inline]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_ref().hash(state);
    }
}

impl<K: Clone> PostingKeyRef<'_, K> {
    /// The owned key, for inserting a posting key the index doesn't have
    /// yet: copies the key, and a string value.
    pub(super) fn to_owned(&self) -> PostingKey<K> {
        PostingKey {
            key: self.key.clone(),
            ordinal: self.ordinal,
            shift: self.shift,
            value: self.value.to_owned(),
        }
    }
}

impl<K: Eq> Equivalent<PostingKey<K>> for PostingKeyRef<'_, K> {
    fn equivalent(&self, owned: &PostingKey<K>) -> bool {
        *self.key == owned.key
            && self.ordinal == owned.ordinal
            && self.shift == owned.shift
            && self.value == owned.value.as_ref()
    }
}

/// Appends `entry` to bucket `size` (`k`) of `buckets`, growing it with empty
/// lists for the buckets in between.
pub(super) fn push_at(
    buckets: &mut Vec<PostingList>,
    size: usize,
    entry: PostingEntry,
) {
    if buckets.len() <= size {
        buckets.resize_with(size + 1, PostingList::new);
    }
    buckets[size].push(entry);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_displays_as_its_id() {
        assert_eq!(PostingEntry::new(4, false).to_string(), "4");
        assert_eq!(PostingEntry::new(4, true).to_string(), "¬4");
        assert_eq!(PostingEntry::END.to_string(), "END");
    }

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
