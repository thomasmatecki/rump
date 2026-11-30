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
//! `client` and `server` run the same workload as commands, split where the
//! network splits them so neither side's cost hides the other's: `client`
//! parses command text and encodes it for the wire; `server` decodes
//! requests, runs them in a `Space` on a `DnfEngine` and encodes the
//! replies.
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
use flatbuffers::FlatBufferBuilder;
use rump::core::commands::grammar::CommandParser;
use rump::core::index::ConjunctionIndex;
use rump::server::engine::DnfEngine;
use rump::server::space::Space;
use workload::{
    ASSIGNMENTS, assignments, boolean_assignments, boolean_conjunctions,
    conjunctions, hot_assignment, id, index_of, insert_text, match_text, name,
    range_assignments, range_conjunctions, repeated_conjunctions, request,
    serve, skewed_assignment,
};

const SIZES: [usize; 3] = [1_000, 10_000, 100_000];

fn match_iter(c: &mut Criterion) {
    let assignments = assignments(id);
    let hot = hot_assignment();
    let skewed = skewed_assignment();
    let boolean_assignments = boolean_assignments();

    let mut group = c.benchmark_group("match_iter");
    for n in SIZES {
        let index = index_of(&conjunctions(n, id));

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

        // Ranges, as integers and as the same ranges on decimal fields of
        // scale 2 and 6, 10² and 10⁶ times wider.
        for (name, scale) in
            [("ranges", 0), ("ranges_scale_2", 2), ("ranges_scale_6", 6)]
        {
            let index = index_of(&range_conjunctions(n, scale));
            let assignments = range_assignments(scale);
            group.throughput(Throughput::Elements(ASSIGNMENTS as u64));
            group.bench_with_input(
                BenchmarkId::new(name, n),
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
        }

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
        let conjunctions = conjunctions(n, id);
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
    // The posting cost of ranges' blocks, as integers and as decimals of
    // scale 2 and 6.
    for (name, scale) in
        [("ranges", 0), ("ranges_scale_2", 2), ("ranges_scale_6", 6)]
    {
        let n = 10_000;
        let conjunctions = range_conjunctions(n, scale);
        group.throughput(Throughput::Elements(n as u64));
        group.bench_with_input(
            BenchmarkId::new(name, n),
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
/// The workload as command text, rendered once.
fn texts(n: usize) -> (Vec<String>, Vec<String>) {
    let inserts = conjunctions(n, name)
        .iter()
        .enumerate()
        .map(|(i, c)| insert_text(i, c))
        .collect();
    let matches = assignments(name).iter().map(|a| match_text(a)).collect();
    (inserts, matches)
}

/// The client's cost of a request: parsing a command line and encoding it
/// for the wire. The server's cost is in `server`.
fn client(c: &mut Criterion) {
    let (inserts, matches) = texts(1_000);
    let parser = CommandParser::new();

    let mut group = c.benchmark_group("client");
    group.throughput(Throughput::Elements(inserts.len() as u64));
    group.bench_function(BenchmarkId::new("insert", inserts.len()), |b| {
        b.iter(|| {
            for text in &inserts {
                black_box(request(&parser, black_box(text)));
            }
        })
    });
    group.throughput(Throughput::Elements(matches.len() as u64));
    group.bench_function(BenchmarkId::new("match", matches.len()), |b| {
        b.iter(|| {
            for text in &matches {
                black_box(request(&parser, black_box(text)));
            }
        })
    });
    group.finish();
}

/// The server's cost of a request: decoding it, name resolution,
/// normalization, locking, running it in a `Space` on a `DnfEngine`, and
/// encoding the reply. Requests are encoded in setup, so the client's
/// parsing isn't counted; that's in `client`.
fn server(c: &mut Criterion) {
    const N: usize = 10_000;
    let parser = CommandParser::new();
    let (inserts, matches) = texts(N);
    let inserts: Vec<Vec<u8>> =
        inserts.iter().map(|t| request(&parser, t)).collect();
    let matches: Vec<Vec<u8>> =
        matches.iter().map(|t| request(&parser, t)).collect();

    let mut fbb = FlatBufferBuilder::new();
    let space = Space::new("bench", DnfEngine::new());
    for bytes in &inserts {
        serve(&space, &mut fbb, bytes);
    }

    let mut group = c.benchmark_group("server");
    group.throughput(Throughput::Elements(ASSIGNMENTS as u64));
    group.bench_function(BenchmarkId::new("match", N), |b| {
        b.iter(|| {
            for bytes in &matches {
                serve(&space, &mut fbb, black_box(bytes));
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
                for bytes in inserts {
                    serve(&space, &mut fbb, black_box(bytes));
                }
                space
            },
            BatchSize::LargeInput,
        )
    });
    group.finish();
}

criterion_group!(benches, match_iter, insert, client, server);
criterion_main!(benches);
