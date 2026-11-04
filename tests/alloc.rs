//! Counts the heap allocations a query makes (#14). A separate test binary,
//! because it installs its own global allocator.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use rump::core::assignment::{Assignment, KeyValue, Value};
use rump::core::index::ConjunctionIndex;
use rump::core::term::{Conjunction, Term};

/// Counts allocations per thread, so tests running in parallel don't see
/// each other's.
struct Counting;

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

fn count() {
    // `try_with`: the counter may already be gone while a thread exits.
    let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count();
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(
        &self,
        ptr: *mut u8,
        layout: Layout,
        new_size: usize,
    ) -> *mut u8 {
        count();
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn allocations(f: impl FnOnce()) -> usize {
    let before = ALLOCATIONS.with(Cell::get);
    f();
    ALLOCATIONS.with(Cell::get) - before
}

fn key(i: usize) -> String {
    format!("k{i}")
}

/// One conjunction of each size `1..=sizes` over keys `k0, k1, …`, all at
/// value 1, so the index has `sizes` buckets.
fn index_with_buckets(sizes: usize) -> ConjunctionIndex {
    let mut index = ConjunctionIndex::new();
    for size in 1..=sizes {
        index.insert(Conjunction::new(
            (0..size)
                .map(|i| Term::is_in(&key(i), vec![Value::Integer(1)]))
                .collect(),
        ));
    }
    index
}

/// `k0 … k5` at value 1, so every bucket up to 6 is scanned.
fn assignment() -> Assignment {
    (0..6)
        .map(|i| KeyValue::new(&key(i), Value::Integer(1)))
        .collect()
}

/// Buffers are reused across buckets, so scanning more of them costs no
/// more allocations.
#[test]
fn query_allocations_do_not_grow_with_bucket_count() {
    let assignment = assignment();
    let one = index_with_buckets(1);
    let six = index_with_buckets(6);

    let mut matched = 0;
    let few = allocations(|| matched = one.match_iter(&assignment).count());
    assert_eq!(matched, 1);
    let many = allocations(|| matched = six.match_iter(&assignment).count());
    assert_eq!(matched, 6);

    assert_eq!(few, many, "1 bucket: {few} allocations, 6 buckets: {many}");
}

/// The key groups, the lines, their sort order and the per-key list
/// scratch: one allocation each for a single-valued assignment.
#[test]
fn query_allocates_a_fixed_handful() {
    let assignment = assignment();
    let index = index_with_buckets(6);

    let n = allocations(|| {
        index.match_iter(&assignment).count();
    });
    assert!(n <= 4, "{n} allocations");
}
