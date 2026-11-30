//! Instruction counts for the `index.rs` workload, under Valgrind's callgrind
//! via [gungraun] (formerly iai-callgrind).
//!
//! Each benchmark runs once, in a process of its own, and callgrind counts
//! only while the benchmark function runs. Setup costs nothing, and the count
//! doesn't depend on the machine, the load or the run, so two versions can
//! be compared directly, to a fraction of a percent, where the wall-clock
//! benchmarks in `index.rs` need a quiet machine and a repeated baseline.
//! What a count can't tell is how long something takes: a cache miss and a
//! register add are one instruction each.
//!
//! Run with `cargo bench --bench instructions`. It needs `valgrind` and a
//! `gungraun-runner` of the same version as the `gungraun` crate on the
//! `PATH`; `.devcontainer/post-create.sh` installs both. A run reports
//! its counts and the change from the previous run, and keeps its callgrind
//! profiles under `target/gungraun` for `callgrind_annotate` or kcachegrind.
//! To compare two versions, run the first with `-- --save-baseline=before`
//! and the second with `-- --baseline=before`; to fail on a regression, add
//! `-- --callgrind-limits='ir=5%'`, as the `Instructions` workflow does.
//!
//! [gungraun]: https://gungraun.github.io/gungraun/

mod workload;

use std::hint::black_box;

use flatbuffers::FlatBufferBuilder;
use gungraun::{
    Callgrind, FlamegraphConfig, LibraryBenchmarkConfig, library_benchmark,
    library_benchmark_group, main,
};
use rump::core::assignment::KeyValue;
use rump::core::commands::grammar::CommandParser;
use rump::core::index::ConjunctionIndex;
use rump::core::schema::FieldId;
use rump::core::term::Conjunction;
use rump::server::engine::DnfEngine;
use rump::server::space::Space;
use workload::{
    assignments, boolean_assignments, boolean_conjunctions, conjunctions,
    hot_assignment, id, index_of, insert_text, match_text, name,
    range_assignments, range_conjunctions, repeated_conjunctions, request,
    serve, skewed_assignment,
};

type Index = ConjunctionIndex<FieldId>;
type Assignment = [KeyValue<'static, FieldId>];
type Assignments = [Vec<KeyValue<'static, FieldId>>];

/// Each benchmark runs in a process of its own, so what setup builds is
/// leaked rather than dropped: a drop inside the benchmark function would
/// be counted.
fn leak<T>(value: T) -> &'static T {
    Box::leak(Box::new(value))
}

/// Runs a benchmark's work once on `input`, in setup where callgrind isn't
/// counting, and returns `input` for the measured run (#88).
///
/// Setup allocates and frees heavily while it builds an index or a space,
/// and glibc keeps the chunks it frees in its bins. The first allocation
/// that misses the thread cache sorts or merges them all, and when that
/// happens inside the benchmark function it's counted as the benchmark's
/// work. How much is left to sort depends on the exact sequence of setup's
/// allocations, so it moves with unrelated changes, with the architecture
/// and with the index size. On #84, `hot n10000` went up 31% on x86_64,
/// all of it in glibc's `_int_malloc`, while rump's own code was unchanged
/// and aarch64 saw +0.07%.
///
/// After one run, the heap is as the work itself leaves it, so the
/// measured run pays only for its own allocations. Every setup that builds
/// an index or a space for a query benchmark goes through this.
fn warmed<T: Copy, R>(input: T, work: impl FnOnce(T) -> R) -> T {
    black_box(work(input));
    input
}

fn index(n: usize) -> &'static Index {
    leak(index_of(&conjunctions(n, id)))
}

fn with_mixed(n: usize) -> (&'static Index, &'static Assignments) {
    warmed((index(n), leak(assignments(id))), count_all)
}

fn with_hot(n: usize) -> (&'static Index, &'static Assignment) {
    warmed((index(n), leak(hot_assignment())), count_one)
}

fn with_skewed(n: usize) -> (&'static Index, &'static Assignment) {
    warmed((index(n), leak(skewed_assignment())), count_one)
}

fn with_repeated(n: usize) -> (&'static Index, &'static Assignments) {
    let index = leak(index_of(&repeated_conjunctions(n)));
    warmed((index, leak(assignments(id))), count_all)
}

fn with_booleans(n: usize) -> (&'static Index, &'static Assignments) {
    let index = leak(index_of(&boolean_conjunctions(n)));
    warmed((index, leak(boolean_assignments())), count_all)
}

/// Ranges as a field of `scale` places stores them: 0 for integers.
fn with_ranges(scale: u32) -> (&'static Index, &'static Assignments) {
    let index = leak(index_of(&range_conjunctions(10_000, scale)));
    warmed((index, leak(range_assignments(scale))), count_all)
}

fn count_one((index, assignment): (&Index, &Assignment)) -> usize {
    index.match_iter(black_box(assignment)).count()
}

fn count_all((index, assignments): (&Index, &Assignments)) -> usize {
    assignments
        .iter()
        .map(|a| index.match_iter(black_box(a)).count())
        .sum()
}

// A batch of random assignments.
#[library_benchmark(setup = with_mixed)]
#[bench::n1000(1_000)]
#[bench::n10000(10_000)]
#[bench::n100000(100_000)]
fn mixed(input: (&Index, &Assignments)) -> usize {
    count_all(input)
}

// Every key at its most common values.
#[library_benchmark(setup = with_hot)]
#[bench::n1000(1_000)]
#[bench::n10000(10_000)]
#[bench::n100000(100_000)]
fn hot(input: (&Index, &Assignment)) -> usize {
    count_one(input)
}

// A common value paired with a rare one.
#[library_benchmark(setup = with_skewed)]
#[bench::n1000(1_000)]
#[bench::n10000(10_000)]
#[bench::n100000(100_000)]
fn skewed(input: (&Index, &Assignment)) -> usize {
    count_one(input)
}

// `mixed`, on an index whose conjunctions repeat keys (#20).
#[library_benchmark(setup = with_repeated)]
#[bench::n1000(1_000)]
#[bench::n10000(10_000)]
#[bench::n100000(100_000)]
fn repeated(input: (&Index, &Assignments)) -> usize {
    count_all(input)
}

// A batch of sets of true boolean fields, on an index of boolean
// fields: #82's `atoms` workload as values.
#[library_benchmark(setup = with_booleans)]
#[bench::n1000(1_000)]
#[bench::n10000(10_000)]
#[bench::n100000(100_000)]
fn booleans(input: (&Index, &Assignments)) -> usize {
    count_all(input)
}

// A batch of assignments on an index of range terms, the ranges as
// integers and as the same ranges on decimal fields of scale 2 and 6,
// 10² and 10⁶ times wider.
#[library_benchmark(setup = with_ranges)]
#[bench::integers(0)]
#[bench::scale_2(2)]
#[bench::scale_6(6)]
fn ranges(input: (&Index, &Assignments)) -> usize {
    count_all(input)
}

// Posting 10,000 conjunctions of range terms, as integers and as decimals
// of scale 2 and 6.
#[library_benchmark(setup = range_conjunctions_of)]
#[bench::integers(0)]
#[bench::scale_2(2)]
#[bench::scale_6(6)]
fn build_range_index(conjunctions: Vec<Conjunction<FieldId>>) -> Index {
    let mut index = Index::new();
    for c in conjunctions {
        index.insert(c);
    }
    index
}

fn range_conjunctions_of(scale: u32) -> Vec<Conjunction<FieldId>> {
    range_conjunctions(10_000, scale)
}

fn conjunctions_of(n: usize) -> Vec<Conjunction<FieldId>> {
    conjunctions(n, id)
}

// The index is returned so that its drop isn't counted.
#[library_benchmark(setup = conjunctions_of)]
#[bench::n1000(1_000)]
#[bench::n10000(10_000)]
#[bench::n100000(100_000)]
fn build_index(conjunctions: Vec<Conjunction<FieldId>>) -> Index {
    let mut index = Index::new();
    for c in conjunctions {
        index.insert(c);
    }
    index
}

type Texts = [String];
type Requests = [Vec<u8>];

fn insert_texts(n: usize) -> Vec<String> {
    conjunctions(n, name)
        .iter()
        .enumerate()
        .map(|(i, c)| insert_text(i, c))
        .collect()
}

fn match_texts() -> Vec<String> {
    assignments(name).iter().map(|a| match_text(a)).collect()
}

fn requests(texts: &[String]) -> Vec<Vec<u8>> {
    let parser = CommandParser::new();
    texts.iter().map(|t| request(&parser, t)).collect()
}

/// The first `n` insert commands, as text.
fn with_insert_texts(n: usize) -> (&'static CommandParser, &'static Texts) {
    (leak(CommandParser::new()), leak(insert_texts(n)))
}

/// The match commands, as text.
fn with_match_texts() -> (&'static CommandParser, &'static Texts) {
    (leak(CommandParser::new()), leak(match_texts()))
}

/// The first `n` insert requests, encoded.
fn with_insert_requests(n: usize) -> &'static Requests {
    leak(requests(&insert_texts(n)))
}

/// A space holding `n` conjunctions, and the match requests to run on it.
fn with_space(n: usize) -> (&'static Space, &'static Requests) {
    let space = leak(Space::new("bench", DnfEngine::new()));
    let mut fbb = FlatBufferBuilder::new();
    for bytes in requests(&insert_texts(n)) {
        serve(space, &mut fbb, &bytes);
    }
    warmed((space, leak(requests(&match_texts()))), serve_all)
}

fn serve_all((space, requests): (&Space, &Requests)) {
    let mut fbb = FlatBufferBuilder::new();
    for bytes in requests {
        serve(space, &mut fbb, black_box(bytes));
    }
}

fn encode_all(parser: &CommandParser, texts: &Texts) {
    for text in texts {
        black_box(request(parser, black_box(text)));
    }
}

// Insert commands, parsed and encoded as the client sends them.
#[library_benchmark(setup = with_insert_texts)]
#[bench::n1000(1_000)]
fn client_insert(input: (&CommandParser, &Texts)) {
    encode_all(input.0, input.1);
}

// A batch of match commands, parsed and encoded as the client sends them.
#[library_benchmark(setup = with_match_texts)]
#[bench::batch()]
fn client_match(input: (&CommandParser, &Texts)) {
    encode_all(input.0, input.1);
}

// A batch of match requests, decoded, run in a space, and replied to.
#[library_benchmark(setup = with_space)]
#[bench::n10000(10_000)]
fn server_match(input: (&Space, &Requests)) {
    serve_all(input);
}

// Insert requests, decoded, run in a fresh space, and replied to. The space
// is returned so that its drop isn't counted.
#[library_benchmark(setup = with_insert_requests)]
#[bench::n1000(1_000)]
fn server_insert(inserts: &Requests) -> Space {
    let space = Space::new("bench", DnfEngine::new());
    let mut fbb = FlatBufferBuilder::new();
    for bytes in inserts {
        serve(&space, &mut fbb, black_box(bytes));
    }
    space
}

library_benchmark_group!(
    name = match_iter,
    benchmarks = [mixed, hot, skewed, repeated, booleans, ranges]
);
library_benchmark_group!(
    name = insert,
    benchmarks = [build_index, build_range_index]
);
library_benchmark_group!(
    name = client,
    benchmarks = [client_insert, client_match]
);
library_benchmark_group!(
    name = server,
    benchmarks = [server_match, server_insert]
);

// A flame graph of each benchmark, and against a baseline (`--baseline`), a
// differential one: functions that grew are red, ones that shrank blue. It
// shows an inlining change at a glance, as in #91, where `RawTable::find`
// moved in and out of `post_at`. They're SVGs beside the callgrind output
// under `target/gungraun`.
main!(
    config = LibraryBenchmarkConfig::default()
        .tool(Callgrind::default().flamegraph(FlamegraphConfig::default())),
    library_benchmark_groups = [match_iter, insert, client, server]
);
