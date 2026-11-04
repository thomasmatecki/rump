# Zero-Copy / Low-Latency Plan

Tracking issue: #17.

Goal: make `MATCH` (assignment → `ConjunctionIndex::match_iter` → `MatchList`)
as low-latency as possible, ideally allocation-free in steady state.

Today a query allocates several times, hashes strings with SipHash, and copies
whole posting lists for any multi-valued key. One structural change, interning
strings as integer ids, enables most of the rest.

None of this is benchmarked yet; the ranking is by reasoning, not measurement.

## Query path, ranked by expected impact

### 1. Intern keys and values as integer ids (`src/dictionary.rs`) — #9

- **Today:** every posting-list lookup hashes and compares a `String` key, plus
  a `String` value for string values (`index/mod.rs:137`).
- **Change:** a dictionary maps each key and value string to a `u32` once. The
  index is keyed by a `u64` `(key_id, value_id)` pair, with a fast integer
  hasher such as foldhash or FxHash.
- **Effect:** a query does one string lookup per assignment entry, then works
  only with integers. A value the index has never seen is rejected right there,
  with no bucket lookups at all.

### 2. One lookup per key-value, not one per bucket — #10

- **Today:** `match_lists_for` runs once for each size bucket `0..=k_max`, and
  each run looks up every key-value of the assignment again. That's
  buckets × key-values hash lookups per query. `match_iter` also scans all
  bucket sizes on every call (`index/mod.rs:171`).
- **Change:** flip the layout to `kv_id → [posting list per size]`, a `Vec`
  indexed by size. Each key-value is looked up once, and the buckets are plain
  array indexing.

### 3. Shrink `PostingEntry` from 16 bytes to 4 — #11

- **Today:** `{ conj_id: usize, negated: bool }` is 16 bytes with padding.
- **Change:** pack it into a `u32` as `(id << 1) | !negated`. The current order
  (by id, negated entries first) then becomes plain integer order.
- **Effect:** four times as many entries per cache line, and every comparison in
  the matching loop becomes a single integer compare.

### 4. Borrow the posting lists instead of using `Rc` snapshots — #12

- **Today:** each `MatchLine` holds an `Rc<PostingList>`, so every line costs a
  reference-count increment and decrement. Worse, `insert` uses copy-on-write:
  if any query result is still alive, it **clones the entire posting list**
  (`index/mod.rs:109`).
- **Change:** `MatchList<'a>` holds `&'a [u32]` slices. Queries become
  zero-copy and inserts never clone.
- **Cost:** the borrow checker forbids inserting while a query result is alive.
  That's natural for a request/response server, but it means dropping the
  `conjunction_index_insert_while_query_result_is_alive` test and the snapshot
  guarantee.
- `Rc` can't cross threads anyway. A multi-threaded server would otherwise need
  `Arc`, whose shared counters slow down under contention. Borrowed slices plus
  a lock or a periodic index swap avoids that.

### 5. Merge multi-valued keys lazily instead of copying — #13

- **Today:** `MatchLine::merged` (`match_list.rs:29`) copies every entry of
  every list for the key into a new `Vec`, sorts it, and dedupes it. The cost
  grows with total posting-list length, on every query that has a
  multi-valued key.
- **Change:** a line that keeps one cursor per list and merges on the fly
  copies nothing.

### 6. Stop allocating per query — #14

- **Today:** `group_by_key` runs `k_max + 2` times per query. Each run allocates
  a `Vec<Vec<&KeyValue>>` and scans the groups linearly, which is quadratic in
  the number of distinct keys. Each bucket also allocates a `lists` vector and
  a `Vec<MatchLine>`.
- **Change:** group once (sort the interned ids so equal keys sit next to each
  other) and reuse scratch buffers across buckets. Passing a reusable
  `QueryScratch` into `match_iter` would make a steady-state query allocate
  nothing.

### 7. Algorithmic fixes in `MatchList::next` — #6, #7

- **Re-sorting:** it fully sorts all lines on every step
  (`match_list.rs:160,197`). Only the first `j + 1` lines need to be in order,
  so a partial selection (`select_nth_unstable`) or an incrementally maintained
  order would do.
- **`skip_to`** scans linearly (`match_list.rs:105`). With long posting lists
  for common values, a galloping or binary search is a large win; the code
  already has a TODO for it (#6).

### 8. Parse `MATCH` input without copying — #15

- **Today:** the command grammar turns every field name and string value into
  an owned `String`.
- **Change:** have it return `&'input str` slices, with `KeyValue<'a>` and
  `Value<'a>` borrowing from the request. With item 1 those slices go straight
  to dictionary lookups, so a `MATCH` never allocates a string.

## Insert path (not latency-critical, but wasteful) — #16

- **`index/mod.rs:99` allocates on every value,** even when the entry already
  exists: a new `String` key and an `Rc` for each one. Interning makes this a
  single integer.
- **`conjunctions: Vec<Conjunction>`** stores a full copy of every conjunction
  and is never read except for its length. It should become a
  `ConjunctionId → document` lookup instead.
- **`Term::negate`** clones the whole term (`term.rs`), even though `expand`
  owns it and could flip the flag in place. Taking `self` by value fixes it.
- **`Term::new`, `is_in` and `not_in`** take `&str` and re-allocate, even
  though callers such as the grammar already have an owned `String`.
- **`simplify`** rebuilds every term: it clones keys and values and hashes them
  into a `HashMap<&str, HashSet<&Value>>`. With interned ids, sorting small
  integer vectors does the same job with almost no allocation.
- **`ExprSource`** copies the expression with `to_string()` on the client.
  Returning a slice borrowed from the input would avoid that.

## Suggested order

1. **Add a benchmark first** (#8) (`criterion`) for `match_iter` on a realistic
   index, plus `insert`, so each change shows a measured effect.
2. **Items 1–3 together:** the dictionary, the `kv_id → per-size posting lists`
   layout, and the `u32` entries. It's one data-model change and the largest
   expected win.
3. **Items 4–6:** borrowed match lists, lazy merging and scratch reuse, giving
   zero-allocation queries.
4. **Item 7**, guided by the benchmark.
5. **Item 8 and the insert-path fixes.**

The defect tests (#1 and #2) should still hold after each step, and step 2
is a natural moment to fix #2's duplicate posting entries.
