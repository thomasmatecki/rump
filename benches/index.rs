//! Wall-clock benchmarks for `ConjunctionIndex::match_iter` and `insert`
//! (#8) on the synthetic index that [`workload`] builds.
//!
//! - `mixed` runs a batch of random assignments.
//! - `hot` puts every key at its most common values.
//! - `skewed` pairs a common value with a rare one, so one long list must
//!   catch up to a short one.
//! - `repeated` is `mixed` on an index whose conjunctions repeat keys (#20).
//! - `booleans` runs a batch of sets of true boolean fields on an index of
//!   boolean fields: #82's `atoms` workload as values.
//!
//! `engine` runs the same workload as command text, parsed and then run in
//! a `Space` on a `DnfEngine`, so parsing, name resolution, normalization
//! and locking are measured too.
//!
//! Run with `cargo bench --bench index`. To compare two versions, build both
//! in the same tree with `--save-baseline <name>`, and run the first one
//! again at the end: the repeat shows the noise floor, which is a few
//! percent here but larger for the microsecond-scale `hot/1000` and `skewed`
//! cases. For a measurement that doesn't depend on the machine, see
//! `instructions.rs`.

mod workload;

use std::hint::black_box;

use criterion::{
    BatchSize, BenchmarkId, Criterion, Throughput, criterion_group,
    criterion_main,
};
use rump::core::commands::grammar::CommandParser;
use rump::core::index::ConjunctionIndex;
use rump::server::engine::DnfEngine;
use rump::server::space::Space;
use workload::{
    ASSIGNMENTS, assignments, boolean_assignments, boolean_conjunctions,
    conjunctions, execute, field, hot_assignment, index_of, insert_text,
    match_text, name, repeated_conjunctions, skewed_assignment,
};

const SIZES: [usize; 3] = [1_000, 10_000, 100_000];

fn match_iter(c: &mut Criterion) {
    let assignments = assignments(field);
    let hot = hot_assignment();
    let skewed = skewed_assignment();
    let boolean_assignments = boolean_assignments();

    let mut group = c.benchmark_group("match_iter");
    for n in SIZES {
        let index = index_of(&conjunctions(n, field));

        // One iteration runs every assignment, so the time is per batch of
        // `ASSIGNMENTS` queries.
        group.throughput(Throughput::Elements(ASSIGNMENTS as u64));
        group.bench_with_input(
            BenchmarkId::new("mixed", n),
            &index,
            |b, index| {
                b.iter(|| {
                    assignments
                        .iter()
                        .map(|a| index.match_iter(black_box(a)).count())
                        .sum::<usize>()
                })
            },
        );

        group.throughput(Throughput::Elements(1));
        group.bench_with_input(
            BenchmarkId::new("hot", n),
            &index,
            |b, index| b.iter(|| index.match_iter(black_box(&hot)).count()),
        );
        group.bench_with_input(
            BenchmarkId::new("skewed", n),
            &index,
            |b, index| b.iter(|| index.match_iter(black_box(&skewed)).count()),
        );

        let repeated = index_of(&repeated_conjunctions(n));
        group.throughput(Throughput::Elements(ASSIGNMENTS as u64));
        group.bench_with_input(
            BenchmarkId::new("repeated", n),
            &repeated,
            |b, index| {
                b.iter(|| {
                    assignments
                        .iter()
                        .map(|a| index.match_iter(black_box(a)).count())
                        .sum::<usize>()
                })
            },
        );

        let booleans = index_of(&boolean_conjunctions(n));
        group.throughput(Throughput::Elements(ASSIGNMENTS as u64));
        group.bench_with_input(
            BenchmarkId::new("booleans", n),
            &booleans,
            |b, index| {
                b.iter(|| {
                    boolean_assignments
                        .iter()
                        .map(|a| index.match_iter(black_box(a)).count())
                        .sum::<usize>()
                })
            },
        );
    }
    group.finish();
}

fn insert(c: &mut Criterion) {
    let mut group = c.benchmark_group("insert");
    for n in SIZES {
        let conjunctions = conjunctions(n, field);
        group.throughput(Throughput::Elements(n as u64));
        group.bench_with_input(
            BenchmarkId::from_parameter(n),
            &conjunctions,
            |b, conjunctions| {
                b.iter_batched(
                    || conjunctions.clone(),
                    |conjunctions| {
                        let mut index = ConjunctionIndex::new();
                        for c in conjunctions {
                            index.insert(c);
                        }
                        index
                    },
                    BatchSize::LargeInput,
                )
            },
        );
    }
    group.finish();
}
/// client's request costs end to end, short of the network.
fn engine(c: &mut Criterion) {
    const N: usize = 10_000;
    let inserts: Vec<String> = conjunctions(N, name)
        .iter()
        .enumerate()
        .map(|(i, c)| insert_text(i, c))
        .collect();
    let matches: Vec<String> =
        assignments(name).iter().map(|a| match_text(a)).collect();

    let parser = CommandParser::new();
    let space = Space::new("bench", DnfEngine::new());
    for text in &inserts {
        execute(&space, &parser, text);
    }

    let mut group = c.benchmark_group("engine");
    group.throughput(Throughput::Elements(ASSIGNMENTS as u64));
    group.bench_function(BenchmarkId::new("match", N), |b| {
        b.iter(|| {
            for text in &matches {
                execute(&space, &parser, black_box(text));
            }
        })
    });

    // The first 1k, into a fresh space each time.
    let inserts = &inserts[..1_000];
    group.throughput(Throughput::Elements(inserts.len() as u64));
    group.bench_function(BenchmarkId::new("insert", inserts.len()), |b| {
        b.iter_batched(
            || Space::new("bench", DnfEngine::new()),
            |space| {
                for text in inserts {
                    execute(&space, &parser, text);
                }
                space
            },
            BatchSize::LargeInput,
        )
    });
    group.finish();
}

criterion_group!(benches, match_iter, insert, engine);
criterion_main!(benches);
