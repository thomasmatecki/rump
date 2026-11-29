//! The synthetic workload (#8) that `index.rs` and `instructions.rs` share,
//! so time and instruction counts are measured on the same data: many
//! conjunctions of mixed size, a skewed value distribution so some posting
//! lists are long, `NOT IN` terms, and multi-valued keys in the assignments.
//!
//! Everything is seeded, so every run and every machine builds the same
//! index and asks it the same questions.
//!
//! The index is keyed by [`FieldId`]s, as a space's engine indexes it. The
//! `*_text` helpers render the same workload as command text, with fields
//! named `k0`, `k1`, …, and [`request`] and [`serve`] split a command's cost
//! where the network splits it: the client parses and encodes, the server
//! decodes, runs and encodes the reply.

use std::hint::black_box;

use flatbuffers::FlatBufferBuilder;

use rump::core::assignment::KeyValue;
use rump::core::commands::grammar::CommandParser;
use rump::core::decimal::UNIT;
use rump::core::index::{ConjunctionIndex, Key};
use rump::core::request::Request;
use rump::core::schema::FieldId;
use rump::core::term::{Conjunction, Interval, Term};
use rump::core::value::Value;
use rump::core::wire;
use rump::server::reply::encode_reply;
use rump::server::space::Space;

pub const KEYS: usize = 20;
pub const VALUES: usize = 100;
pub const ASSIGNMENTS: usize = 64;
/// Boolean fields in the `boolean_*` workload.
pub const BOOLEANS: usize = 1_000;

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

    /// A boolean field's number, skewed towards 0 as [`value`](Self::value)
    /// is, so a few fields' lists are very long.
    fn boolean(&mut self) -> u32 {
        let u = self.next() as f64 / u64::MAX as f64;
        ((BOOLEANS as f64 * u.powi(4)) as u32).min(BOOLEANS as u32 - 1)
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
pub fn id(k: usize) -> FieldId {
    FieldId::new(k as u32)
}

/// Key number `k` as command text names it.
pub fn name(k: usize) -> String {
    format!("k{k}")
}

/// 1–4 positive terms of 1–3 values each, on distinct keys. One in five also
/// excludes values on another key, and one in fifty is all-negative. Each
/// key number becomes `key` of it.
pub fn conjunctions<K: Key>(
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
                        ranges: Vec::new(),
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
pub fn repeated_conjunctions(n: usize) -> Vec<Conjunction<FieldId>> {
    let mut rng = Rng(0x5eed_0003);
    conjunctions(n, id)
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
                ranges: Vec::new(),
            });
            Conjunction::simplify(&terms).unwrap_or(c)
        })
        .collect()
}

/// 8 keys each, two of them with 2–3 values. Each key number becomes `key`
/// of it.
pub fn assignments<K: Clone>(
    key: impl Fn(usize) -> K,
) -> Vec<Vec<KeyValue<'static, K>>> {
    let mut rng = Rng(0x5eed_0002);
    (0..ASSIGNMENTS)
        .map(|_| {
            rng.keys(8)
                .iter()
                .enumerate()
                .flat_map(|(i, &k)| {
                    let n = if i < 2 { 2 + rng.below(2) } else { 1 };
                    (0..n)
                        .map(|_| KeyValue::new(key(k), rng.value()))
                        .collect::<Vec<_>>()
                })
                .collect()
        })
        .collect()
}

/// Every key at its most common values, so every line is a long list.
pub fn hot_assignment() -> Vec<KeyValue<'static, FieldId>> {
    (0..8)
        .flat_map(|k| [0, 1].map(|v| KeyValue::new(id(k), v)))
        .collect()
}

/// One key at its most common value, one at its rarest. In bucket 2 the
/// long list keeps skipping ahead to the short one, which is where seeking
/// beats stepping.
pub fn skewed_assignment() -> Vec<KeyValue<'static, FieldId>> {
    vec![
        KeyValue::new(id(0), 0),
        KeyValue::new(id(1), VALUES as i64 - 1),
    ]
}

pub fn index_of(
    conjunctions: &[Conjunction<FieldId>],
) -> ConjunctionIndex<FieldId> {
    let mut index = ConjunctionIndex::new();
    for c in conjunctions {
        index.insert(c.clone());
    }
    index
}

/// 1–4 literals on boolean fields below `BOOLEANS`, `f = TRUE` or, one
/// time in five, `NOT f`. Seeded and drawn as #82's atoms were, so the two
/// indexes hold the same propositions. Repeated fields are simplified
/// away, or make the conjunction unsatisfiable, so it's skipped: somewhat
/// fewer than `n` come back.
pub fn boolean_conjunctions(n: usize) -> Vec<Conjunction<FieldId>> {
    let mut rng = Rng(0x5eed_0004);
    (0..n)
        .filter_map(|_| {
            let terms: Vec<Term<FieldId>> = (0..1 + rng.below(4))
                .map(|_| Term {
                    key: FieldId::new(rng.boolean()),
                    negated: rng.chance(20),
                    values: vec![Value::Boolean(true)],
                    ranges: Vec::new(),
                })
                .collect();
            Conjunction::simplify(&terms)
        })
        .collect()
}

/// About 20 fields at `TRUE` each, without repeats; the rest are absent.
pub fn boolean_assignments() -> Vec<Vec<KeyValue<'static, FieldId>>> {
    let mut rng = Rng(0x5eed_0005);
    (0..ASSIGNMENTS)
        .map(|_| {
            let mut fields: Vec<u32> = (0..20).map(|_| rng.boolean()).collect();
            fields.sort_unstable();
            fields.dedup();
            fields
                .into_iter()
                .map(|f| KeyValue::new(FieldId::new(f), true))
                .collect()
        })
        .collect()
}

/// 1–3 range terms on distinct keys, each `[lo, lo + width]` with `lo`
/// drawn as [`value`](Rng::value) is and `width` below 20, one time in five
/// `NOT`, all in units of `scale`: 1 for integers, and [`UNIT`] for the same
/// ranges on decimal fields, which the index stores as millionths. The two
/// differ only in how wide a range is in integers, which is what decides
/// how many blocks it posts.
pub fn range_conjunctions(n: usize, scale: i64) -> Vec<Conjunction<FieldId>> {
    let mut rng = Rng(0x5eed_0006);
    (0..n)
        .filter_map(|_| {
            let keys = 1 + rng.below(3);
            let terms: Vec<Term<FieldId>> = rng
                .keys(keys)
                .into_iter()
                .map(|k| {
                    let lo = rng.value();
                    let hi = lo + rng.below(20) as i64;
                    Term {
                        key: id(k),
                        negated: rng.chance(20),
                        values: Vec::new(),
                        ranges: vec![
                            Interval::new(lo * scale, hi * scale).unwrap(),
                        ],
                    }
                })
                .collect();
            Conjunction::simplify(&terms)
        })
        .collect()
}

/// Assignments for [`range_conjunctions`] of the same `scale`: about 8
/// keys, each with a value, decimals with a fraction of a unit.
pub fn range_assignments(scale: i64) -> Vec<Vec<KeyValue<'static, FieldId>>> {
    let mut rng = Rng(0x5eed_0007);
    (0..ASSIGNMENTS)
        .map(|_| {
            rng.keys(8)
                .into_iter()
                .map(|k| {
                    let fraction = if scale == UNIT {
                        rng.below(UNIT as usize) as i64
                    } else {
                        0
                    };
                    KeyValue::new(id(k), rng.value() * scale + fraction)
                })
                .collect()
        })
        .collect()
}

/// `k3 IN {1, 5} AND k7 NOT IN {2}`.
pub fn expr_text(c: &Conjunction<String>) -> String {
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

pub fn insert_text(i: usize, c: &Conjunction<String>) -> String {
    format!("INSERT {} MATCHING {{id={i}}}", expr_text(c))
}

/// `MATCH {k3=1 k3=5 k7=2}`.
pub fn match_text(a: &[KeyValue<'_, String>]) -> String {
    let attributes: Vec<String> = a
        .iter()
        .map(|kv| format!("{}={}", kv.key, kv.value))
        .collect();
    format!("MATCH {{{}}}", attributes.join(" "))
}

/// The client's half of a request: parses a command line and encodes it
/// for the wire, as `rump`'s shell does before sending it. Every attribute goes
/// by name, as from a client that hasn't cached ids.
pub fn request(parser: &CommandParser, text: &str) -> Vec<u8> {
    let command = parser.parse_str(text).expect("valid command");
    wire::encode(&Request::from(command))
}

/// The server's half of a request: decodes it, runs it in `space` and
/// encodes the reply into `fbb`, as a network connection does for each
/// frame.
pub fn serve(space: &Space, fbb: &mut FlatBufferBuilder<'_>, request: &[u8]) {
    let request = wire::decode(request).expect("valid request");
    let result = space.execute(request);
    if let Err(e) = &result {
        panic!("command fails: {e}");
    }
    black_box(encode_reply(fbb, &result));
}
