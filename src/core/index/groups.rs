//! The assignment's posting lists, looked up once per query and grouped
//! by (field, ordinal): one group per line of every bucket.

use super::posting::{IndexValueRef, PostingKeyRef, PostingList};
use super::range::block_of;
use super::{ConjunctionIndex, Key, Ordinal};
use crate::core::assignment::KeyValue;
use crate::core::value::ValueRef;

/// One key-value of the assignment that the index contains: its key, the
/// ordinal of the `∈` terms these lists are for, and their posting lists.
pub(super) struct KeyedPostings<'a, K> {
    pub(super) key: &'a K,
    pub(super) ordinal: Ordinal,
    /// One posting list per bucket, indexed by conjunction size `k`.
    pub(super) buckets: &'a [PostingList],
}

/// The key-value pairs of an assignment that an index contains, in groups
/// by field.
///
/// Each pair has its posting lists, one list for each conjunction size. The
/// index has no postings for the other pairs of the assignment, so they are
/// not in a group.
///
/// The pairs are in key order. Thus, the values of one field are next to
/// each other, and [`iter`](Self::iter) finds each group with one scan.
///
/// [`new`](Self::new) makes the groups one time for each query. It does all
/// the hash lookups of the query.
pub(super) struct KeyGroups<'a, K>(Vec<KeyedPostings<'a, K>>);

impl<'a, K: Key> KeyGroups<'a, K> {
    /// The keys are borrowed from the index's copy, so the groups live as
    /// long as the index, not the assignment.
    pub(super) fn new(
        index: &'a ConjunctionIndex<K>,
        assignment: &[KeyValue<'_, K>],
    ) -> Self {
        // Sized for every key-value, so dropping unknown ones never grows it,
        // unless repeated terms on a key add more.
        let mut kvs = Vec::with_capacity(assignment.len());
        for kv in assignment {
            Self::push_postings(index, kv, &mut kvs);
        }
        // `iter` groups neighbours, so bring each (key, ordinal) together:
        // the assignment's keys come in any order, and `push_postings`
        // interleaves ordinals. Order within a group doesn't matter, since a
        // line takes the smallest entry of its lists.
        kvs.sort_unstable_by_key(|p| (p.key, p.ordinal));
        Self(kvs)
    }

    /// One slice per (field, ordinal): each `∈` term on a key gets its
    /// own line.
    pub(super) fn iter(&self) -> impl Iterator<Item = &[KeyedPostings<'a, K>]> {
        self.0
            .chunk_by(|a, b| (a.key, a.ordinal) == (b.key, b.ordinal))
    }

    /// Number of groups: distinct fields, counting each `∈` term on a
    /// repeated key.
    pub(super) fn len(&self) -> usize {
        self.iter().count()
    }

    /// Number of key-values: at most one posting list each per bucket.
    pub(super) fn pairs(&self) -> usize {
        self.0.len()
    }

    /// Pushes `kv`'s posting lists to `out`, one [`KeyedPostings`] per
    /// ordinal posted under it: none if nothing is. The key is the index's
    /// copy, so the result outlives `kv`. The reading half of
    /// [`ConjunctionIndex::post`]: the two build posting keys the same way.
    ///
    /// A loop that pushes, not an iterator `out` extends from: a
    /// `filter_map` that [`new`](Self::new) extended from added
    /// instructions to every lookup (#46: up to +2.9% on `match_iter`).
    #[tracing::instrument(level = "trace", skip(index, out))]
    fn push_postings(
        index: &'a ConjunctionIndex<K>,
        kv: &KeyValue<'_, K>,
        out: &mut Vec<KeyedPostings<'a, K>>,
    ) {
        let spread = index.spread(&kv.key);
        let value = IndexValueRef::from(kv.value);
        // An ordinal can be missing below one that isn't: `tag ∈ {a} ∧
        // tag ∈ {b}` posts `b` only at 1. So try each.
        for ordinal in 0..=spread.top_ordinal {
            // The value itself, as `=` and `IN` post it.
            Self::push_posting(index, &kv.key, ordinal, 0, value, out);
            // And, for an integer, the block it falls in at each shift a
            // range posted on this key.
            if let ValueRef::Integer(v) = kv.value {
                for shift in spread.block_shifts() {
                    let block = IndexValueRef::Integer(block_of(v, shift));
                    Self::push_posting(
                        index, &kv.key, ordinal, shift, block, out,
                    );
                }
            }
        }
    }

    /// Pushes the lists of `(key, ordinal, shift, value)` to `out`, if the
    /// index has that posting key.
    #[inline]
    fn push_posting(
        index: &'a ConjunctionIndex<K>,
        key: &K,
        ordinal: Ordinal,
        shift: u8,
        value: IndexValueRef<'_>,
        out: &mut Vec<KeyedPostings<'a, K>>,
    ) {
        let probe = PostingKeyRef {
            key,
            ordinal,
            shift,
            value,
        };
        if let Some((posting_key, buckets)) = index.index.get_key_value(&probe)
        {
            out.push(KeyedPostings {
                key: &posting_key.key,
                ordinal,
                buckets,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::index::fixtures::*;
    use crate::core::schema::FieldId;

    /// Each group's (key, ordinal) pairs, one per key-value, in order.
    fn shape(groups: &KeyGroups<'_, FieldId>) -> Vec<Vec<(FieldId, Ordinal)>> {
        groups
            .iter()
            .map(|g| g.iter().map(|p| (*p.key, p.ordinal)).collect())
            .collect()
    }

    /// Pairs given in any order come out grouped by (key, ordinal), in key
    /// order: `tag=b` and `tag=c` share ordinal 1's group, and `b` also has
    /// ordinal 0's, as the doc example's `c5` posts them.
    #[test]
    fn groups_by_key_then_ordinal_in_key_order() {
        let index = doc_example();
        let assignment = [
            kv(TAG, "c"),
            kv(STATE, "CA"),
            kv(AGE, 3),
            kv(TAG, "b"),
            kv(GENDER, "M"),
        ];
        let groups = KeyGroups::new(&index, &assignment);
        assert_eq!(
            shape(&groups),
            [
                vec![(AGE, 0)],
                vec![(GENDER, 0)],
                vec![(STATE, 0)],
                vec![(TAG, 0)],
                vec![(TAG, 1), (TAG, 1)],
            ]
        );
    }

    /// A pair the index has at no ordinal adds nothing, and a key with only
    /// such pairs makes no group.
    #[test]
    fn drops_pairs_the_index_lacks() {
        let index = doc_example();
        let groups = KeyGroups::new(
            &index,
            &[kv(AGE, 99), kv(COLOR, "red"), kv(AGE, 3)],
        );
        assert_eq!(shape(&groups), [vec![(AGE, 0)]]);

        let none = KeyGroups::new(&index, &[kv(COLOR, "red")]);
        assert_eq!((none.len(), none.pairs()), (0, 0));
    }

    /// `len` counts groups, and `pairs` key-values: the sum of the groups'
    /// sizes.
    #[test]
    fn len_and_pairs_count_groups_and_key_values() {
        let index = doc_example();
        let assignment = [
            kv(AGE, 3),
            kv(AGE, 4),
            kv(STATE, "CA"),
            kv(TAG, "b"),
            kv(TAG, "c"),
        ];
        let groups = KeyGroups::new(&index, &assignment);
        // (age, 0) with 3 and 4, (state, 0), (tag, 0) with b, and (tag, 1)
        // with b and c.
        assert_eq!(groups.len(), 4);
        assert_eq!(groups.pairs(), 6);
        assert_eq!(
            groups.pairs(),
            groups.iter().map(<[_]>::len).sum::<usize>()
        );
    }

    /// A value is looked up at every ordinal its key has, and kept at each
    /// one the index posts it under (#95).
    #[test]
    fn finds_each_ordinal_a_value_is_posted_at() {
        let index = doc_example();
        let ordinals = |kv| {
            let groups = KeyGroups::new(&index, &[kv]);
            groups
                .iter()
                .flatten()
                .map(|p| p.ordinal)
                .collect::<Vec<_>>()
        };
        assert_eq!(ordinals(kv(AGE, 3)), [0]);
        assert_eq!(ordinals(kv(STATE, "CA")), [0]);
        assert_eq!(ordinals(kv(TAG, "b")), [0, 1]);
        assert_eq!(ordinals(kv(TAG, "c")), [1]);
    }

    /// An integer on a key with range blocks also finds the block it falls
    /// in, at that block's shift: another key-value in the integer's own
    /// group, so the field still makes one line.
    #[test]
    fn range_blocks_join_the_integers_group() {
        let mut index = ConjunctionIndex::new();
        index.insert(conj(vec![range(AGE, 0, 1000)]));
        index.insert(conj(vec![is_in(AGE, vec![8.into()])]));

        let groups = KeyGroups::new(&index, &[kv(AGE, 8)]);
        assert_eq!(shape(&groups), [vec![(AGE, 0), (AGE, 0)]]);
        assert_eq!(groups.len(), 1);

        // Without the exact posting, the block alone still finds it.
        let mut blocks_only = ConjunctionIndex::new();
        blocks_only.insert(conj(vec![range(AGE, 0, 1000)]));
        let groups = KeyGroups::new(&blocks_only, &[kv(AGE, 8)]);
        assert_eq!(shape(&groups), [vec![(AGE, 0)]]);
    }
}
