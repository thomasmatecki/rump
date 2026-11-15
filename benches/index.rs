//! Benchmarks for `ConjunctionIndex::match_iter` and `insert` on a synthetic
//! index (#8): many conjunctions of mixed size, a skewed value distribution so
//! some posting lists are long, `NOT IN` terms, and multi-valued keys in the
//! assignments.
//!
//! - `mixed` runs a batch of random assignments.
//! - `hot` puts every key at its most common values.
//! - `skewed` pairs a common value with a rare one, so one long list must
//!   catch up to a short one.
//!
//! The index is keyed by [`FieldId`]s, as a space's engine indexes it.
//! `engine` runs the same workload as command text, with fields named `k0`,
//! `k1`, …, parsed and then run in a `Space` on a `DnfEngine`, so parsing,
//! name resolution, normalization and locking are measured too.
//!
//! Run with `cargo bench`. To compare two versions, build both in the same
//! tree with `--save-baseline <name>`, and run the first one again at the end:
//! the repeat shows the noise floor, which is a few percent here but larger
//! for the microsecond-scale `hot/1000` and `skewed` cases.

use std::hint::black_box;

use criterion::{
    BatchSize, BenchmarkId, Criterion, Throughput, criterion_group,
    criterion_main,
};
use rump::core::assignment::OwnedKeyValue;
use rump::core::commands::grammar::CommandParser;
use rump::core::index::{ConjunctionIndex, Key};
use rump::core::schema::FieldId;
use rump::core::term::{Conjunction, Term};
use rump::core::value::Value;
use rump::server::engine::DnfEngine;
use rump::server::space::Space;

const KEYS: usize = 20;
const VALUES: usize = 100;
const SIZES: [usize; 3] = [1_000, 10_000, 100_000];
const ASSIGNMENTS: usize = 64;

/// xorshift64*: deterministic across runs and machines, so every run indexes
/// the same data.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }

    /// Heavily skewed towards 0, like `country = 'US'` in real targeting
    /// data: `⌊VALUES · u⁴⌋` for uniform `u` gives value 0 about 32% of draws
    /// and value 99 about 0.25%, so a few posting lists are very long.
    fn value(&mut self) -> i64 {
        let u = self.next() as f64 / u64::MAX as f64;
        ((VALUES as f64 * u.powi(4)) as i64).min(VALUES as i64 - 1)
    }

    fn values(&mut self, n: usize) -> Vec<Value> {
        (0..n).map(|_| Value::Integer(self.value())).collect()
    }

    /// `n` distinct key numbers, below `KEYS`.
    fn keys(&mut self, n: usize) -> Vec<usize> {
        let mut keys: Vec<usize> = Vec::with_capacity(n);
        while keys.len() < n {
            let k = self.below(KEYS);
            if !keys.contains(&k) {
                keys.push(k);
            }
        }
        keys
    }
}

/// Key number `k` as the index sees it.
fn field(k: usize) -> FieldId {
    FieldId::new(k as u32)
}

/// Key number `k` as command text names it.
fn name(k: usize) -> String {
    format!("k{k}")
}

/// 1–4 positive terms of 1–3 values each, on distinct keys. One in five also
/// excludes values on another key, and one in fifty is all-negative. Each
/// key number becomes `key` of it.
fn conjunctions<K: Key>(
    n: usize,
    key: impl Fn(usize) -> K,
) -> Vec<Conjunction<K>> {
    let mut rng = Rng(0x5eed_0001);
    (0..n)
        .map(|_| {
            let positive = if rng.chance(2) { 0 } else { 1 + rng.below(4) };
            let negated = usize::from(positive == 0 || rng.chance(20));
            let keys = rng.keys(positive + negated);
            let terms: Vec<Term<K>> = keys
                .iter()
                .enumerate()
                .map(|(i, &k)| {
                    let n = 1 + rng.below(3);
                    Term {
                        key: key(k),
                        negated: i >= positive,
                        values: rng.values(n),
                    }
                })
                .collect();
            Conjunction::simplify(&terms).expect("satisfiable")
        })
        .collect()
}

/// `conjunctions`, keyed by field, but one in four also has a second `∈`
/// term on its first positive key, so the index holds repeated keys (#20).
/// A second term implied by the first is simplified away, so somewhat
/// fewer than a quarter repeat.
fn repeated_conjunctions(n: usize) -> Vec<Conjunction<FieldId>> {
    let mut rng = Rng(0x5eed_0003);
    conjunctions(n, field)
        .into_iter()
        .map(|c| {
            let first = c.terms().iter().find(|t| !t.negated).cloned();
            let Some(first) = first.filter(|_| rng.chance(25)) else {
                return c;
            };
            let mut terms = c.terms().to_vec();
            let n = 1 + rng.below(3);
            terms.push(Term {
                key: first.key,
                negated: false,
                values: rng.values(n),
            });
            Conjunction::simplify(&terms).unwrap_or(c)
        })
        .collect()
}

/// 8 keys each, two of them with 2–3 values. Each key number becomes `key`
/// of it.
fn assignments<K: Clone>(
    key: impl Fn(usize) -> K,
) -> Vec<Vec<OwnedKeyValue<K>>> {
    let mut rng = Rng(0x5eed_0002);
    (0..ASSIGNMENTS)
        .map(|_| {
            rng.keys(8)
                .iter()
                .enumerate()
                .flat_map(|(i, &k)| {
                    let n = if i < 2 { 2 + rng.below(2) } else { 1 };
                    rng.values(n)
                        .into_iter()
                        .map(|v| OwnedKeyValue::from_parts(key(k), v))
                        .collect::<Vec<_>>()
                })
                .collect()
        })
        .collect()
}

/// Every key at its most common values, so every line is a long list.
fn hot_assignment() -> Vec<OwnedKeyValue<FieldId>> {
    (0..8)
        .flat_map(|k| {
            [0, 1]
                .map(|v| OwnedKeyValue::from_parts(field(k), Value::Integer(v)))
        })
        .collect()
}

/// One key at its most common value, one at its rarest. In bucket 2 the
/// long list keeps skipping ahead to the short one, which is where seeking
/// beats stepping.
fn skewed_assignment() -> Vec<OwnedKeyValue<FieldId>> {
    vec![
        OwnedKeyValue::from_parts(field(0), Value::Integer(0)),
        OwnedKeyValue::from_parts(field(1), Value::Integer(VALUES as i64 - 1)),
    ]
}

fn index_of(
    conjunctions: &[Conjunction<FieldId>],
) -> ConjunctionIndex<FieldId> {
    let mut index = ConjunctionIndex::new();
    for c in conjunctions {
        index.insert(c.clone());
    }
    index
}

fn match_iter(c: &mut Criterion) {
    let assignments = assignments(field);
    let hot = hot_assignment();
    let skewed = skewed_assignment();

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

/// `k3 IN {1, 5} AND k7 NOT IN {2}`.
fn expr_text(c: &Conjunction<String>) -> String {
    let terms: Vec<String> = c
        .terms()
        .iter()
        .map(|t| {
            let values: Vec<String> =
                t.values.iter().map(ToString::to_string).collect();
            let op = if t.negated { "NOT IN" } else { "IN" };
            format!("{} {op} {{{}}}", t.key, values.join(", "))
        })
        .collect();
    terms.join(" AND ")
}

fn insert_text(i: usize, c: &Conjunction<String>) -> String {
    format!("INSERT {} MATCHING {{id={i}}}", expr_text(c))
}

/// `MATCH {k3=1 k3=5 k7=2}`.
fn match_text(a: &[OwnedKeyValue<String>]) -> String {
    let fields: Vec<String> = a
        .iter()
        .map(|kv| format!("{}={}", kv.key(), kv.value()))
        .collect();
    format!("MATCH {{{}}}", fields.join(" "))
}

/// Parses `text` and runs it in `space`, as the console does. The response
/// borrows the engine, so it is consumed inside the lock.
fn execute(space: &Space, parser: &CommandParser, text: &str) {
    let command = parser.parse_str(text).expect("valid command");
    space.execute(command, |result| {
        black_box(result.expect("command runs"));
    })
}

/// Text through the parser and `Space::execute`, at one index size: what a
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
