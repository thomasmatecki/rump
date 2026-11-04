# Issue tracker index

TODO markers in the code are `TODO(#N)`, where `#N` is a GitHub issue on
`thomasmatecki/rump`. Ignored defect tests use `#[ignore = "#N"]`. Sites are
relative to `src/core/` unless they start with `server/` or `client`. Keep this
table in sync with GitHub (`/todos` does it).

| #  | State  | Kind        | Title                                                        | Sites |
|----|--------|-------------|--------------------------------------------------------------|-------|
| 1  | closed | bug         | All-negative conjunctions never match (fixed in 72d16a8)     | — |
| 2  | closed | bug         | Duplicate/overlapping posting entries (fixed in eaa5dc3)     | — |
| 3  | closed | bug         | Queries mutate the index (fixed in d9abf5f)                  | — |
| 4  | open   | enhancement | Grammar: ordering comparisons and negative integer literals  | `expr/grammar.lalrpop`; 3 ignored tests in `expr/grammar_tests.rs`; docs |
| 5  | closed | enhancement | `DisjunctiveNormalForm` has no way to get conjunctions out (fixed in cce2b38) | — |
| 6  | open   | enhancement | `MatchList::skip_to`: galloping/binary search                | `index/match_list.rs` (tried, slower on benches; see issue) |
| 7  | open   | enhancement | `MatchList::next`: partial selection instead of full sort    | `index/match_list.rs` |
| 8  | closed | perf        | Add criterion benchmarks for `match_iter` and `insert` (fixed in 2bbf5f5) | — |
| 9  | open   | perf        | Intern keys and values as integer ids with a fast hasher     | `index/mod.rs`, new `dictionary.rs` |
| 10 | open   | perf        | Index layout: one lookup per key-value, lists per size       | `index/mod.rs` `match_lists_for`/`match_iter` |
| 11 | open   | perf        | Pack `PostingEntry` into a `u32`                             | `index/posting.rs` |
| 12 | open   | perf        | Borrow posting lists in `MatchList` instead of `Rc` snapshots | `index/match_list.rs`, `index/mod.rs` `insert` |
| 13 | closed | perf        | Merge multi-valued keys lazily in `MatchLine` (fixed in 965fecc) | — |
| 14 | open   | perf        | Allocation-free queries: group once, reuse scratch           | `index/mod.rs` `group_by_key`, `match_iter` |
| 15 | open   | perf        | Parse `MATCH`/`INSERT` input without copying strings         | `commands/grammar.lalrpop` |
| 16 | open   | perf        | Reduce allocations on the insert path (checklist)            | `index/mod.rs` `insert`, `term.rs`, `expr/normalize.rs` |
| 17 | open   | tracking    | Zero-copy / low-latency query path                           | `notes/ZeroCopy.md` |
| 18 | open   | enhancement | Server: accept commands over a network socket                | `server/network.rs` `serve` |
| 19 | open   | enhancement | Client: connect to a server and send commands                | `client.rs` `run` |
| 20 | open   | bug         | Repeated positive terms on one key never match               | `term.rs` `Conjunction::size`, `index/mod.rs` `match_lists_for`; 1 ignored test |

#6 and #7 are also labelled `performance` and belong to #17.
