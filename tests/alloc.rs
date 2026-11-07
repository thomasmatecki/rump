//! Counts the heap allocations a query makes (#14). A separate test binary,
//! because it installs its own global allocator.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use rump::core::assignment::{Assignment, KeyValue, Value};
use rump::core::commands::grammar::CommandParser;
use rump::core::index::ConjunctionIndex;
use rump::core::term::{Conjunction, Term};
use rump::server::engine::{DnfEngine, Engine, InvalidExpression, Response};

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

/// The simplified conjunction of `terms`, which must be satisfiable.
fn conj(terms: Vec<Term>) -> Conjunction {
    Conjunction::simplify(&terms).expect("satisfiable")
}

/// One conjunction of each size `1..=sizes` over keys `k0, k1, …`, all at
/// value 1, so the index has `sizes` buckets.
fn index_with_buckets(sizes: usize) -> ConjunctionIndex {
    let mut index = ConjunctionIndex::new();
    for size in 1..=sizes {
        index.insert(conj(
            (0..size)
                .map(|i| Term::is_in(key(i), vec![Value::Integer(1)]))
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

/// Conjunctions of every size in `sizes`, with terms `ki ∈ {1, 2}`. Each
/// size gets one conjunction per rotation of `k0 … k5`, so every bucket has
/// lists for all six keys and both values of each.
fn two_valued_index(
    sizes: impl IntoIterator<Item = usize>,
) -> ConjunctionIndex {
    let mut index = ConjunctionIndex::new();
    for size in sizes {
        for start in 0..6 {
            index.insert(conj(
                (start..start + size)
                    .map(|i| {
                        Term::is_in(
                            key(i % 6),
                            vec![Value::Integer(1), Value::Integer(2)],
                        )
                    })
                    .collect(),
            ));
        }
    }
    index
}

/// `k0 … k5` at values 1 and 2, so every key gets a merged line.
fn two_valued_assignment() -> Assignment {
    (0..6)
        .flat_map(|i| [1, 2].map(|v| KeyValue::new(&key(i), Value::Integer(v))))
        .collect()
}

/// A merged line's cursor buffer is reused across buckets too (#24), so a
/// multi-valued query costs no more allocations for more buckets. Two
/// buckets against six: from the second bucket on, the spare-buffer pool
/// itself is one allocation.
#[test]
fn multi_valued_query_allocations_do_not_grow_with_bucket_count() {
    let assignment = two_valued_assignment();
    let two = two_valued_index([5, 6]);
    let six = two_valued_index(1..=6);

    let mut matched = 0;
    let few = allocations(|| matched = two.match_iter(&assignment).count());
    assert_eq!(matched, 12);
    let many = allocations(|| matched = six.match_iter(&assignment).count());
    assert_eq!(matched, 36);

    assert_eq!(few, many, "2 buckets: {few} allocations, 6 buckets: {many}");
}

/// Parses `text` and runs it, as the console does. Parsing is part of what
/// the engine tests below count.
fn execute<'e>(
    engine: &'e mut dyn Engine,
    text: &str,
) -> Result<Response<'e>, InvalidExpression> {
    let command = CommandParser::new().parse_str(text).expect("valid command");
    engine.execute(command)
}

/// An engine holding `n` documents, all matched by `MATCH {a=1}`.
fn engine_matching_all(n: usize) -> DnfEngine {
    let mut engine = DnfEngine::new();
    for i in 0..n {
        let insert =
            format!("INSERT a IN {{1}} MATCHING {{id={i} name='doc{i}'}}");
        execute(&mut engine, &insert).expect("valid INSERT");
    }
    engine
}

/// Without a projection, a `MATCH` borrows the documents it returns (#26):
/// 1000 matches cost only a few more allocations than 10, for the vectors
/// that grow by doubling, not one or more per document.
#[test]
fn engine_match_does_not_allocate_per_document() {
    let mut few_docs = engine_matching_all(10);
    let mut many_docs = engine_matching_all(1000);

    let run = |engine: &mut DnfEngine, expected: usize| {
        allocations(|| match execute(engine, "MATCH {a=1}") {
            Ok(Response::Documents(docs)) => assert_eq!(docs.len(), expected),
            other => panic!("expected documents, got {other:?}"),
        })
    };
    let few = run(&mut few_docs, 10);
    let many = run(&mut many_docs, 1000);

    assert!(
        many - few < 16,
        "10 matches: {few} allocations, 1000 matches: {many}"
    );
}

/// A `MATCH` borrows its keys and string values from the command text
/// (#15), so string values cost no more allocations than integers.
#[test]
fn engine_match_does_not_copy_strings_from_the_command() {
    let mut engine = engine_matching_all(1);
    let mut run = |text: &str| {
        allocations(|| {
            execute(&mut engine, text).expect("valid MATCH");
        })
    };
    let ints = run("MATCH {a=1 b=2 c=3 d=4 e=5 f=6 g=7 h=8}");
    let strings = run("MATCH {a=1 b='x' c='y' d='z' e='w' f='v' g='u' h='t'}");
    assert_eq!(ints, strings, "integers: {ints}, strings: {strings}");
}

/// What the server does with a received `MATCH` (#18): validate the bytes
/// and borrow a `Command` from them. String values cost no more allocations
/// than integers, so nothing is copied out of the frame (#15).
#[test]
fn decoding_an_archived_match_does_not_copy_strings() {
    use rkyv::rancor;
    use rump::core::commands::ast::Command;
    use rump::core::wire;

    let archive = |text: &str| {
        let parsed = CommandParser::new().parse_str(text).expect("parses");
        rkyv::to_bytes::<rancor::Error>(&wire::Command::from(&parsed))
            .expect("serializes")
    };
    let decode = |bytes: &[u8]| {
        allocations(|| {
            let archived =
                rkyv::access::<wire::ArchivedCommand, rancor::Error>(bytes)
                    .expect("valid");
            let command = Command::try_from(archived).expect("valid command");
            assert!(matches!(command, Command::Match { .. }));
        })
    };
    let ints = decode(&archive("MATCH {a=1 b=2 c=3 d=4 e=5 f=6 g=7 h=8}"));
    let strings = decode(&archive(
        "MATCH {a=1 b='x' c='y' d='z' e='w' f='v' g='u' h='t'}",
    ));
    assert_eq!(ints, strings, "integers: {ints}, strings: {strings}");
    assert!(ints <= 1, "only the key-value Vec: {ints} allocations");
}
