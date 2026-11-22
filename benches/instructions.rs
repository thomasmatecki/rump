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

use gungraun::{library_benchmark, library_benchmark_group, main};
use rump::core::assignment::KeyValue;
use rump::core::commands::grammar::CommandParser;
use rump::core::index::{AtomStore, ConjunctionIndex, DocumentIndex};
use rump::core::schema::FieldId;
use rump::core::term::Conjunction;
use rump::server::engine::DnfEngine;
use rump::server::space::Space;
use workload::{
    assignments, atom_assignments, atom_conjunctions, atom_index_of,
    conjunctions, execute, field, hot_assignment, index_of, insert_text,
    match_text, name, repeated_conjunctions, skewed_assignment,
};

type Index = DocumentIndex<FieldId>;
type Assignment = [KeyValue<'static, FieldId>];
type Assignments = [Vec<KeyValue<'static, FieldId>>];

/// Each benchmark runs in a process of its own, so what setup builds is
/// leaked rather than dropped: a drop inside the benchmark function would
/// be counted.
fn leak<T>(value: T) -> &'static T {
    Box::leak(Box::new(value))
}

fn index(n: usize) -> &'static Index {
    leak(index_of(&conjunctions(n, field)))
}

fn with_mixed(n: usize) -> (&'static Index, &'static Assignments) {
    (index(n), leak(assignments(field)))
}

fn with_hot(n: usize) -> (&'static Index, &'static Assignment) {
    (index(n), leak(hot_assignment()))
}

fn with_skewed(n: usize) -> (&'static Index, &'static Assignment) {
    (index(n), leak(skewed_assignment()))
}

fn with_repeated(n: usize) -> (&'static Index, &'static Assignments) {
    (
        leak(index_of(&repeated_conjunctions(n))),
        leak(assignments(field)),
    )
}

fn count_all(index: &Index, assignments: &Assignments) -> usize {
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
    count_all(input.0, input.1)
}

// Every key at its most common values.
#[library_benchmark(setup = with_hot)]
#[bench::n1000(1_000)]
#[bench::n10000(10_000)]
#[bench::n100000(100_000)]
fn hot(input: (&Index, &Assignment)) -> usize {
    input.0.match_iter(black_box(input.1)).count()
}

// A common value paired with a rare one.
#[library_benchmark(setup = with_skewed)]
#[bench::n1000(1_000)]
#[bench::n10000(10_000)]
#[bench::n100000(100_000)]
fn skewed(input: (&Index, &Assignment)) -> usize {
    input.0.match_iter(black_box(input.1)).count()
}

// `mixed`, on an index whose conjunctions repeat keys (#20).
#[library_benchmark(setup = with_repeated)]
#[bench::n1000(1_000)]
#[bench::n10000(10_000)]
#[bench::n100000(100_000)]
fn repeated(input: (&Index, &Assignments)) -> usize {
    count_all(input.0, input.1)
}

type AtomIndex = ConjunctionIndex<AtomStore>;

fn with_atoms(n: usize) -> (&'static AtomIndex, &'static [Vec<u32>]) {
    (
        leak(atom_index_of(&atom_conjunctions(n))),
        leak(atom_assignments()),
    )
}

// A batch of sets of true atoms, on an index of propositional atoms.
#[library_benchmark(setup = with_atoms)]
#[bench::n1000(1_000)]
#[bench::n10000(10_000)]
#[bench::n100000(100_000)]
fn atoms(input: (&AtomIndex, &[Vec<u32>])) -> usize {
    let (index, assignments) = input;
    assignments
        .iter()
        .map(|a| index.match_iter(black_box(a)).count())
        .sum()
}

fn conjunctions_of(n: usize) -> Vec<Conjunction<FieldId>> {
    conjunctions(n, field)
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

/// A space holding `n` conjunctions, and the match commands to run on it.
fn space_with(
    n: usize,
) -> (&'static Space, &'static CommandParser, &'static Texts) {
    let parser = leak(CommandParser::new());
    let space = leak(Space::new("bench", DnfEngine::new()));
    for (i, c) in conjunctions(n, name).iter().enumerate() {
        execute(space, parser, &insert_text(i, c));
    }
    let matches: Vec<String> =
        assignments(name).iter().map(|a| match_text(a)).collect();
    (space, parser, leak(matches))
}

/// The first `n` insert commands.
fn inserts(n: usize) -> (&'static CommandParser, &'static Texts) {
    let inserts: Vec<String> = conjunctions(n, name)
        .iter()
        .enumerate()
        .map(|(i, c)| insert_text(i, c))
        .collect();
    (leak(CommandParser::new()), leak(inserts))
}

// A batch of match commands, parsed and run in a space.
#[library_benchmark(setup = space_with)]
#[bench::n10000(10_000)]
fn engine_match(input: (&Space, &CommandParser, &Texts)) {
    let (space, parser, matches) = input;
    for text in matches {
        execute(space, parser, black_box(text));
    }
}

// Insert commands, parsed and run in a fresh space, which is returned so
// that its drop isn't counted.
#[library_benchmark(setup = inserts)]
#[bench::n1000(1_000)]
fn engine_insert(input: (&CommandParser, &Texts)) -> Space {
    let (parser, inserts) = input;
    let space = Space::new("bench", DnfEngine::new());
    for text in inserts {
        execute(&space, parser, black_box(text));
    }
    space
}

library_benchmark_group!(
    name = match_iter,
    benchmarks = [mixed, hot, skewed, repeated, atoms]
);
library_benchmark_group!(name = insert, benchmarks = build_index);
library_benchmark_group!(
    name = engine,
    benchmarks = [engine_match, engine_insert]
);

main!(library_benchmark_groups = [match_iter, insert, engine]);
