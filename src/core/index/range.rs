//! Range terms as blocks: aligned runs of integers that post like values.
//!
//! A block at shift `s` is the `2^s` integers that agree on all but their
//! low `s` bits, named by those leading bits (its *prefix*). Every integer
//! is in exactly one block per shift, found with a shift right, so a query
//! value finds the blocks that hold it with one lookup per shift. A range
//! is posted as the few blocks that tile it exactly ([`blocks`]).
//!
//! Blocks are taken over integers as `u64`s with the sign bit flipped,
//! which keeps their order and puts `i64::MIN` at 0, so negative and
//! positive integers tile the same way.
//!
//! Shifts are multiples of [`SHIFT_STEP`]: fewer shifts mean fewer lookups
//! per query value but more blocks per range.

use crate::core::term::Interval;

/// Bits between consecutive shifts: shifts 0, 4, 8, …, 64. A range takes
/// at most `2 · (2^4 - 1) = 30` blocks per shift, and a query value up to
/// 16 lookups beyond its exact one.
pub(super) const SHIFT_STEP: u8 = 4;

/// One block of a range, as it's posted: under `shift`, with `value` the
/// integer itself at shift 0 (the same key as `field = value`) and the
/// prefix above it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Block {
    pub shift: u8,
    pub value: i64,
}

/// The blocks that tile `range`, smallest value first: disjoint, each
/// aligned to its size, together exactly `range`. Each is the largest that
/// starts at the next value still to cover and stays inside `range`:
///
/// ```text
/// [3, 1000]: [3] … [15], then sixteens to 255, two 256s to 767,
///            sixteens to 991, then [992] … [1000]       (53 blocks)
/// ```
pub(super) fn blocks(range: Interval) -> impl Iterator<Item = Block> {
    // u128, so the end of the last block, 2^64, doesn't overflow.
    let end = u128::from(ordered(range.hi()));
    let mut next = u128::from(ordered(range.lo()));
    std::iter::from_fn(move || {
        if next > end {
            return None;
        }
        let mut shift = 0;
        while shift < 64 {
            let size = 1u128 << (shift + SHIFT_STEP);
            if next % size != 0 || next + size - 1 > end {
                break;
            }
            shift += SHIFT_STEP;
        }
        let start = next as u64;
        next += 1u128 << shift;
        Some(Block {
            shift,
            value: if shift == 0 {
                unordered(start)
            } else {
                prefix(start, shift)
            },
        })
    })
}

/// The value posted for `v`'s block at `shift` (≥ 1), for a query.
pub(super) fn block_of(v: i64, shift: u8) -> i64 {
    prefix(ordered(v), shift)
}

/// `u`'s leading `64 - shift` bits, as an `i64`. Below 2⁶³ for any shift
/// of 1 or more, so the cast keeps it.
fn prefix(u: u64, shift: u8) -> i64 {
    u.checked_shr(u32::from(shift)).unwrap_or(0) as i64
}

/// `v` with its sign bit flipped, in the same order as `v`.
fn ordered(v: i64) -> u64 {
    (v as u64) ^ (1 << 63)
}

fn unordered(u: u64) -> i64 {
    (u ^ (1 << 63)) as i64
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn iv(lo: i64, hi: i64) -> Interval {
        Interval::new(lo, hi).unwrap()
    }

    /// Each block's first and last integer.
    fn spans(range: Interval) -> Vec<(i64, i64)> {
        blocks(range)
            .map(|b| {
                if b.shift == 0 {
                    return (b.value, b.value);
                }
                let start = (b.value as u64)
                    .checked_shl(u32::from(b.shift))
                    .unwrap_or(0);
                let last = start
                    | 1u64
                        .checked_shl(u32::from(b.shift))
                        .map_or(u64::MAX, |s| s - 1);
                (unordered(start), unordered(last))
            })
            .collect()
    }

    #[test]
    fn small_range_is_single_values() {
        assert_eq!(
            blocks(iv(5, 12)).collect::<Vec<_>>(),
            (5..=12)
                .map(|v| Block { shift: 0, value: v })
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn range_from_3_to_1000_takes_53_blocks() {
        let shifts: Vec<u8> = blocks(iv(3, 1000)).map(|b| b.shift).collect();
        let count = |s| shifts.iter().filter(|&&x| x == s).count();
        assert_eq!((count(0), count(4), count(8)), (13 + 9, 15 + 14, 2));
    }

    /// `age BETWEEN 3 AND 7` posts five single values, where
    /// `age >= 3 AND age <= 7` posts two one-sided ranges.
    #[test]
    fn range_from_3_to_7_takes_5_blocks_at_shift_0() {
        let shifts: Vec<u8> = blocks(iv(3, 7)).map(|b| b.shift).collect();
        assert_eq!(shifts, [0; 5]);
    }

    #[test]
    fn whole_domain_is_one_block() {
        assert_eq!(
            blocks(iv(i64::MIN, i64::MAX)).collect::<Vec<_>>(),
            [Block {
                shift: 64,
                value: 0
            }]
        );
    }

    #[test]
    fn query_finds_the_block_it_is_in() {
        // [16, 31] is the block at shift 4 holding 25.
        let block = blocks(iv(16, 31)).next().unwrap();
        assert_eq!(block.shift, 4);
        assert_eq!(block_of(25, 4), block.value);
        assert_ne!(block_of(32, 4), block.value);
    }

    fn arb_end() -> impl Strategy<Value = i64> {
        prop_oneof![any::<i64>(), -300i64..=300, Just(i64::MIN), Just(i64::MAX),]
    }

    proptest! {
        /// The blocks tile the range exactly, in order, each aligned to its
        /// size, within the bound.
        #[test]
        fn blocks_tile_the_range(a in arb_end(), b in arb_end()) {
            let range = iv(a.min(b), a.max(b));
            let spans = spans(range);
            prop_assert!(spans.len() <= 30 * 16 + 1, "{} blocks", spans.len());
            prop_assert_eq!(spans.first().unwrap().0, range.lo());
            prop_assert_eq!(spans.last().unwrap().1, range.hi());
            for pair in spans.windows(2) {
                prop_assert_eq!(pair[0].1.checked_add(1), Some(pair[1].0));
            }
            for (block, (lo, _)) in blocks(range).zip(&spans) {
                if block.shift > 0 && block.shift < 64 {
                    prop_assert_eq!(block_of(*lo, block.shift), block.value);
                }
            }
        }
    }
}
