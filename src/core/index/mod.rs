//! An inverted index for assignment to conjunction lookup. Based on the DNF
//! algorithm described in: "Indexing Boolean Expressions"; Proc. 35th Int'l
//! Conf. on Very Large Data Bases (PVLDB) (2009), pp. 37-48

pub mod match_list;
pub mod posting;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::core::assignment::{Assignment, KeyValue};
use crate::core::term::{Conjunction, Term};
use match_list::{MatchLine, MatchList};
use posting::{ConjunctionId, PostingEntry, PostingList};

/// An inverted index for conjunctions. This is used to quickly find candidate
/// conjunctions that match a given assignment. The index is organized by the
/// size of the conjunctions, and for each size, it maintains a mapping from
/// key-value pairs to posting lists of conjunction IDs, each flagged as
/// positive (∈) or negated (∉).
///
/// For example, after inserting these in order:
///
/// ```text
/// c0: age ∈ {3}                                 size 1
/// c1: age ∈ {3} ∧ state ∈ {NY}                  size 2
/// c2: age ∈ {3} ∧ gender ∈ {M} ∧ state ∉ {CA}   size 2
/// c3: age ∈ {3, 4}                              size 1
/// c4: state ∉ {CA, NY}                          size 0
///
/// index
/// ┌──────┬──────────────────────────────────────┐
/// │ size │ (key, value) → posting list          │
/// ├──────┼──────────────────────────────────────┤
/// │ 0    │ (state, CA)  → [(c4, ∉)]             │
/// │      │ (state, NY)  → [(c4, ∉)]             │
/// ├──────┼──────────────────────────────────────┤
/// │ 1    │ (age, 3)     → [(c0, ∈), (c3, ∈)]    │
/// │      │ (age, 4)     → [(c3, ∈)]             │
/// ├──────┼──────────────────────────────────────┤
/// │ 2    │ (age, 3)     → [(c1, ∈), (c2, ∈)]    │
/// │      │ (state, NY)  → [(c1, ∈)]             │
/// │      │ (gender, M)  → [(c2, ∈)]             │
/// │      │ (state, CA)  → [(c2, ∉)]             │
/// └──────┴──────────────────────────────────────┘
///
/// conjunctions: [c0, c1, c2, c3, c4]
/// ```
///
/// - A conjunction's size is its number of positive terms. All of its terms,
///   negated ones included, post only into that size's bucket. That is why
///   `(age, 3)` has a separate list in buckets 1 and 2.
/// - A term posts once per value, so `age ∈ {3, 4}` appears under both.
/// - Lists are in [`ConjunctionId`] order because ids are assigned in
///   insertion order.
/// - Buckets are created on first insert.
/// - Size-0 conjunctions are also listed positively in `zero` (`[(c4, ∈)]`
///   here); see [`match_lists_for`](Self::match_lists_for).
pub struct ConjunctionIndex {
    /// Posting lists are `Rc` so a [`MatchList`] can snapshot them without
    /// holding a borrow of the index.
    index: HashMap<usize, HashMap<Rc<KeyValue>, Rc<PostingList>>>,
    /// A positive entry for every size-0 conjunction. The paper's synthetic
    /// always-true predicate `Z`, kept out of the key-value space: an
    /// all-negative conjunction has no positive posting of its own, so without
    /// this line an assignment that avoids its exclusions never reaches it.
    zero: Rc<PostingList>,
    /// Addressed by [`ConjunctionId`].
    conjunctions: Vec<Conjunction>,
}

impl ConjunctionIndex {
    pub fn new() -> Self {
        Self {
            index: HashMap::new(),
            zero: Rc::new(PostingList::new()),
            conjunctions: Vec::new(),
        }
    }

    /// Ids increase with each insert, so appending keeps every posting list
    /// sorted.
    ///
    /// Posts the [simplified](Conjunction::simplify) form, which the match
    /// algorithm needs: at most one entry per (key, value, conjunction), and
    /// no `∈` value also excluded. An unsatisfiable conjunction still gets an
    /// id but posts nothing, so it never matches.
    pub fn insert(&mut self, conjunction: Conjunction) -> ConjunctionId {
        let idx = self.conjunctions.len();
        let Some(conjunction) = Conjunction::simplify(conjunction.terms())
        else {
            self.conjunctions.push(conjunction);
            return idx;
        };
        let size = conjunction.size();

        if size == 0 {
            // Copy-on-write, as for the posting lists below.
            Rc::make_mut(&mut self.zero).push(PostingEntry::new(idx, false));
        }

        let posting_list = self.index.entry(size).or_default();

        // `simplify` leaves overlapping `∈` terms on one key when neither
        // implies the other, e.g. `tag ∈ {a, b} ∧ tag ∈ {b, c}`; post their
        // shared values once.
        let mut posted = HashSet::new();
        for Term {
            key,
            negated,
            values,
        } in conjunction.terms()
        {
            for value in values {
                if !posted.insert((key, value)) {
                    continue;
                }
                let kv = Rc::new(KeyValue::new(key, value.clone()));
                let postings = posting_list.entry(Rc::clone(&kv)).or_default();

                // Copy-on-write: `match_lists_for` hands out `Rc::clone`s of
                // the posting lists, so one may still be referenced by a query
                // result the caller is holding. `make_mut` pushes in place
                // when the list is unshared, and clones it first when it is
                // not - leaving that earlier result on the snapshot it was
                // built from. Only the first write to a shared list pays for
                // the clone; the index's copy is unshared again afterwards.
                let postings_rc = Rc::make_mut(postings);
                postings_rc.push(PostingEntry::new(idx, *negated));
            }
        }

        self.conjunctions.push(conjunction);

        idx
    }

    /// Builds a [`MatchList`] over the size-`size` bucket for `assignment`.
    ///
    /// Bucket 0 always gets the `zero` line, which every assignment satisfies.
    /// It counts as the one line a size-0 conjunction needs, and the
    /// assignment's lines can only knock conjunctions out of it with negated
    /// entries.
    ///
    /// The result is a snapshot: it shares the posting lists as they are now,
    /// and a later [`insert`](Self::insert) copies rather than mutates them,
    /// so conjunctions added afterwards are not visible to it.
    pub fn match_lists_for(
        &self,
        assignment: &Assignment,
        size: usize,
    ) -> MatchList {
        if let Some(k_posting_lists) = self.index.get(&size) {
            // One match line per distinct key, not per (key, value): `k` counts
            // keys, so several values of one key must not satisfy it alone.
            let mut v = group_by_key(assignment)
                .into_iter()
                .filter_map(|kvs| {
                    let lists: Vec<_> = kvs
                        .into_iter()
                        .filter_map(|kv| k_posting_lists.get(kv))
                        .collect();
                    match lists.as_slice() {
                        [] => None,
                        [entries] => Some(MatchLine::new(Rc::clone(entries))),
                        _ => Some(MatchLine::merged(&lists)),
                    }
                })
                .collect::<Vec<_>>();
            if size == 0 {
                v.push(MatchLine::new(Rc::clone(&self.zero)));
            }
            MatchList::new(size, v)
        } else {
            MatchList::new(size, Vec::new())
        }
    }

    /// Test-only: how many size buckets the index currently holds. Used to
    /// assert that queries do not mutate the index. See #3.
    #[cfg(test)]
    pub fn bucket_count(&self) -> usize {
        self.index.len()
    }

    /// Scans only buckets `0..=min(distinct keys, largest size)`. A
    /// conjunction that needs more keys than the assignment has can't match.
    pub fn match_iter(
        &self,
        assignment: &Assignment,
    ) -> impl Iterator<Item = ConjunctionId> {
        let i_max = self.index.keys().max().cloned().unwrap_or(0);
        let k_max = group_by_key(assignment).len().min(i_max);

        (0..=k_max).flat_map(|k| self.match_lists_for(assignment, k))
    }
}

impl Default for ConjunctionIndex {
    fn default() -> Self {
        Self::new()
    }
}

/// Groups an assignment's key-values by key, in first-seen key order.
fn group_by_key(assignment: &Assignment) -> Vec<Vec<&KeyValue>> {
    let mut groups: Vec<Vec<&KeyValue>> = Vec::new();
    for kv in assignment {
        match groups.iter_mut().find(|g| g[0].key() == kv.key()) {
            Some(group) => group.push(kv),
            None => groups.push(vec![kv]),
        }
    }
    groups
}

#[cfg(test)]
mod tests {

    use crate::core::assignment::Value;

    use super::*;

    use test_case::test_case;

    use lazy_static::lazy_static;

    lazy_static! {

        // age ∈ {3}
        static ref C0: Vec<Term> = vec![Term::is_in("age", vec![Value::Integer(3)],
        )];

        // age ∈ {3} ∧ state ∈ {NY}
        static ref C1: Vec<Term> = vec![
            Term::is_in("age", vec![Value::Integer(3)]),
            Term::is_in("state", vec![Value::String("NY".to_string())]),
        ];

        // age ∈ {3} ∧ gender ∈ {F}
        static ref C2: Vec<Term> = vec![
            Term::is_in("age", vec![Value::Integer(3)]),
            Term::is_in("gender", vec![Value::String("F".to_string())]),
        ];

        // age ∈ {3} ∧ gender ∈ {M} ∧ state /∈ {CA} 2
        static ref C3: Vec<Term> = vec![
            Term::is_in("age", vec![Value::Integer(3)]),
            Term::is_in("gender", vec![Value::String("M".to_string())]),
            Term::not_in("state", vec![Value::String("CA".to_string())],
            ),
        ];

        // state ∈ {CA} ∧ gender ∈ {M}
        static ref C4: Vec<Term> = vec![
            Term::is_in("state", vec![Value::String("CA".to_string())]),
            Term::is_in("gender", vec![Value::String("M".to_string())]),
        ];

        // age ∈ {3, 4}
        static ref C5: Vec<Term> = vec![Term::is_in("age", vec![Value::Integer(3), Value::Integer(4)],
        )];

        //  state /∈ {CA, NY}
        static ref C6: Vec<Term> = vec![Term::not_in("state", vec![
                Value::String("CA".to_string()),
                Value::String("NY".to_string()),
            ],
        )];
    }

    #[test_case(0, 0 ; "no match k=0")]
    #[test_case(1, 1 ; "match k=1")]
    #[test_case(2, 0 ; "no match k=2")]
    fn conjunction_index_match_list_one_term_assignment(
        k: usize,
        expected: usize,
    ) {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(Conjunction::new(C0.clone()));

        let assignment = vec![KeyValue::new("age", Value::Integer(3))];

        let match_list = inverted_index.match_lists_for(&assignment, k);
        assert_eq!(match_list.size(), expected);
    }

    #[test_case(0, 0 ; "no match k=0")]
    #[test_case(1, 1 ; "match k=1")]
    #[test_case(2, 0 ; "no match k=2")]
    #[test_case(3, 0 ; "no match k=3")]
    #[test_case(4, 0 ; "no match k=4")]
    #[test_case(5, 0 ; "no match k=5")]
    fn conjunction_index_match_list_one_of_four_term_assignment(
        k: usize,
        expected: usize,
    ) {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(Conjunction::new(C0.clone()));

        let assignment = vec![
            KeyValue::new("age", Value::Integer(3)),
            KeyValue::new("state", Value::String("CA".to_string())),
            KeyValue::new("gender", Value::String("M".to_string())),
            KeyValue::new("income", Value::String("High".to_string())),
        ];

        let match_list = inverted_index.match_lists_for(&assignment, k);
        assert_eq!(match_list.size(), expected);
    }

    #[test_case(0, 0 ; "no match k=0")]
    #[test_case(1, 0 ; "no match k=1")]
    #[test_case(2, 2 ; "match k=2")]
    #[test_case(3, 0 ; "no match k=3")]
    #[test_case(4, 0 ; "no match k=4")]
    #[test_case(5, 0 ; "no match k=5")]
    fn conjunction_index_match_list_two_of_two_term_assignment(
        k: usize,
        expected: usize,
    ) {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(Conjunction::new(C1.clone()));

        let assignment = vec![
            KeyValue::new("age", Value::Integer(3)),
            KeyValue::new("state", Value::String("NY".to_string())),
        ];

        let match_list = inverted_index.match_lists_for(&assignment, k);
        assert_eq!(match_list.size(), expected);
    }

    #[test_case(0, 2 ; "state and zero lines k=0")]
    #[test_case(1, 1 ; "one match k=1")]
    #[test_case(2, 3 ; "three matches k=2")]
    #[test_case(3, 0 ; "no match k=3")]
    fn conjunction_index_match_list_multi_term_assignment(
        k: usize,
        expected: usize,
    ) {
        let mut inverted_index = ConjunctionIndex::new();
        // |---+-------------+------------------------+
        // | K |  Key        | Posting List           |
        // |---+-------------+------------------------+
        // | 0 | (state, CA) | (6, /∈)                |
        // |   | zero        | (6, ∈)                 |
        // |---+-------------+------------------------+
        // | 1 | (age, 3)    | (5, ∈)                 |
        // |---+-------------+------------------------+
        // | 2 | (age, 3)    | (1, ∈)  (2, ∈)  (3, ∈) |
        // |   | (state, CA) | (3, /∈) (4, ∈)         |
        // |   | (gender, M) | (3, ∈)  (4, ∈)         |
        // |---+-------------+------------------------+
        inverted_index.insert(Conjunction::new(C1.clone()));
        inverted_index.insert(Conjunction::new(C2.clone()));
        inverted_index.insert(Conjunction::new(C3.clone()));
        inverted_index.insert(Conjunction::new(C4.clone()));
        inverted_index.insert(Conjunction::new(C5.clone()));
        inverted_index.insert(Conjunction::new(C6.clone()));

        let assignment = vec![
            KeyValue::new("age", Value::Integer(3)),
            KeyValue::new("state", Value::String("CA".to_string())),
            KeyValue::new("gender", Value::String("M".to_string())),
        ];

        let match_list = inverted_index.match_lists_for(&assignment, k);
        print!("match_list: {:?}", match_list);
        assert_eq!(match_list.size(), expected);
    }

    #[test_case(C0.clone() ; "single term match")]
    #[test_case(C4.clone() ; "double term match")]
    #[test_case(C5.clone() ; "single two item term match")]
    fn conjunction_index_match_iter_matches_assignment(conjunction: Vec<Term>) {
        let mut inverted_index = ConjunctionIndex::new();
        inverted_index.insert(Conjunction::new(conjunction));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&vec![
                KeyValue::new("age", Value::Integer(3)),
                KeyValue::new("state", Value::String("CA".to_string())),
                KeyValue::new("gender", Value::String("M".to_string())),
            ])
            .collect();

        assert_eq!(matches, vec![0]);
    }

    #[test_case(C1.clone() ; "one of two terms match 1")]
    #[test_case(C2.clone() ; "one of two terms match 2")]
    #[test_case(C3.clone() ; "one of three terms not match")]
    #[test_case(C6.clone() ; "one item one term not match")]
    fn conjunction_index_match_iter_mismatches_assignment(
        conjunction: Vec<Term>,
    ) {
        let mut inverted_index = ConjunctionIndex::new();
        inverted_index.insert(Conjunction::new(conjunction));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&vec![
                KeyValue::new("age", Value::Integer(3)),
                KeyValue::new("state", Value::String("CA".to_string())),
                KeyValue::new("gender", Value::String("M".to_string())),
            ])
            .collect();
        assert_eq!(matches.len(), 0);
    }

    #[test]
    fn conjunction_index_match_iter_multi_term_assignment() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(Conjunction::new(C0.clone()));
        inverted_index.insert(Conjunction::new(C1.clone()));
        inverted_index.insert(Conjunction::new(C2.clone()));
        inverted_index.insert(Conjunction::new(C3.clone()));
        inverted_index.insert(Conjunction::new(C4.clone()));
        inverted_index.insert(Conjunction::new(C5.clone()));
        inverted_index.insert(Conjunction::new(C6.clone()));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&vec![
                KeyValue::new("age", Value::Integer(3)),
                KeyValue::new("state", Value::String("CA".to_string())),
                KeyValue::new("gender", Value::String("M".to_string())),
            ])
            .collect();

        assert_eq!(matches.len(), 3);
        println!("matches: {:?}", matches);
    }

    /// A multi-valued assignment hits `tag ∈ {a, b}` through two values of
    /// one key; the conjunction is still yielded only once.
    #[test]
    fn conjunction_index_match_iter_multivalued_assignment_yields_one_match() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(Conjunction::new(vec![Term::is_in(
            "tag",
            vec![
                Value::String("a".to_string()),
                Value::String("b".to_string()),
            ],
        )]));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&vec![
                KeyValue::new("tag", Value::String("a".to_string())),
                KeyValue::new("tag", Value::String("b".to_string())),
            ])
            .collect();

        assert_eq!(matches, vec![0]);
    }

    /// Two values of one key must not stand in for a second required key:
    /// `tag ∈ {a, b} ∧ color ∈ {red}` needs `color`, which is absent.
    #[test]
    fn conjunction_index_match_iter_multivalued_key_counts_once_toward_k() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(Conjunction::new(vec![
            Term::is_in(
                "tag",
                vec![
                    Value::String("a".to_string()),
                    Value::String("b".to_string()),
                ],
            ),
            Term::is_in("color", vec![Value::String("red".to_string())]),
        ]));

        let tags = vec![
            KeyValue::new("tag", Value::String("a".to_string())),
            KeyValue::new("tag", Value::String("b".to_string())),
        ];
        let matches: Vec<ConjunctionId> =
            inverted_index.match_iter(&tags).collect();
        assert!(matches.is_empty(), "color is absent, got {:?}", matches);

        let mut with_color = tags.clone();
        with_color
            .push(KeyValue::new("color", Value::String("red".to_string())));
        let matches: Vec<ConjunctionId> =
            inverted_index.match_iter(&with_color).collect();
        assert_eq!(matches, vec![0]);
    }

    /// `tag ∈ {a} ∧ tag ∉ {b}` fails when the assignment carries `tag = b`
    /// alongside `tag = a`: the excluded value knocks it out.
    #[test]
    fn conjunction_index_match_iter_multivalued_key_negation_wins() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(Conjunction::new(vec![
            Term::is_in("tag", vec![Value::String("a".to_string())]),
            Term::not_in("tag", vec![Value::String("b".to_string())]),
        ]));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&vec![
                KeyValue::new("tag", Value::String("a".to_string())),
                KeyValue::new("tag", Value::String("b".to_string())),
            ])
            .collect();
        assert!(matches.is_empty(), "tag = b is excluded, got {:?}", matches);
    }

    // ---- Fixed defects ----------------------------------------------------

    /// `state ∉ {CA, NY}` is a size-0 conjunction. It matches an assignment
    /// that hits none of its negative postings.
    #[test]
    fn conjunction_index_match_iter_all_negative_conjunction_matches() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(Conjunction::new(C6.clone()));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&vec![KeyValue::new(
                "state",
                Value::String("TX".to_string()),
            )])
            .collect();

        assert_eq!(matches, vec![0]);
    }

    /// With the negated key absent from the assignment, `state ∉ {CA, NY}` is
    /// vacuously satisfied.
    #[test]
    fn conjunction_index_match_iter_all_negative_conjunction_key_absent() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(Conjunction::new(C6.clone()));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&vec![KeyValue::new("age", Value::Integer(3))])
            .collect();

        assert_eq!(matches, vec![0]);
    }

    /// Only the all-negative conjunction whose exclusions the assignment hits
    /// drops out of bucket 0; the others, and positive ones, are unaffected.
    #[test]
    fn conjunction_index_match_iter_all_negative_conjunction_excluded() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(Conjunction::new(C6.clone()));
        inverted_index.insert(Conjunction::new(vec![Term::not_in(
            "age",
            vec![Value::Integer(3)],
        )]));
        inverted_index.insert(Conjunction::new(vec![Term::is_in(
            "age",
            vec![Value::Integer(3)],
        )]));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&vec![
                KeyValue::new("state", Value::String("CA".to_string())),
                KeyValue::new("age", Value::Integer(4)),
            ])
            .collect();
        assert_eq!(matches, vec![1]);

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&vec![KeyValue::new("age", Value::Integer(3))])
            .collect();
        assert_eq!(matches, vec![0, 2]);
    }

    /// `age ∈ {3, 3}` posts one entry, so the id is yielded once.
    #[test]
    fn conjunction_index_match_iter_duplicate_values_in_term() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(Conjunction::new(vec![Term::is_in(
            "age",
            vec![Value::Integer(3), Value::Integer(3)],
        )]));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&vec![KeyValue::new("age", Value::Integer(3))])
            .collect();

        assert_eq!(matches, vec![0]);
    }

    /// `b ∈ {2} ∧ b ∉ {3} ∧ b ∈ {2, 3}` simplifies to `b ∈ {2} ∧ b ∉ {3}`,
    /// size 1, which the one match line for `b` can reach.
    #[test]
    fn conjunction_index_match_iter_repeated_positive_key_matches() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(Conjunction::new(vec![
            Term::is_in("b", vec![Value::Integer(2)]),
            Term::not_in("b", vec![Value::Integer(3)]),
            Term::is_in("b", vec![Value::Integer(2), Value::Integer(3)]),
        ]));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&vec![KeyValue::new("b", Value::Integer(2))])
            .collect();

        assert_eq!(matches, vec![0]);
    }

    /// `c ∉ {2} ∧ c ∈ {2}` is unsatisfiable, so it posts nothing. Posted
    /// as-is, `step_off` would advance past the negative entry onto the
    /// positive one in the same line and match.
    #[test]
    fn conjunction_index_match_iter_contradictory_terms_never_match() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(Conjunction::new(vec![
            Term::not_in("c", vec![Value::Integer(2)]),
            Term::is_in("c", vec![Value::Integer(2)]),
        ]));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&vec![KeyValue::new("c", Value::Integer(2))])
            .collect();

        assert!(matches.is_empty(), "unsatisfiable, got {:?}", matches);
    }

    // ---- Known defects ----------------------------------------------------
    //
    // The tests below assert the *correct* behaviour and currently FAIL, so
    // they are `#[ignore]`d; run them with `cargo test -- --ignored`. Each is
    // paired with a `TODO(#N)` comment at the site that needs fixing.

    /// TODO(#20): `tag ∈ {a} ∧ tag ∈ {b}` is satisfied by `{tag=a, tag=b}`,
    /// but its size is 2 and key `tag` makes only one match line.
    #[test]
    #[ignore = "#20"]
    fn conjunction_index_match_iter_incomparable_positive_terms_on_one_key() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(Conjunction::new(vec![
            Term::is_in("tag", vec![Value::String("a".to_string())]),
            Term::is_in("tag", vec![Value::String("b".to_string())]),
        ]));

        let matches: Vec<ConjunctionId> = inverted_index
            .match_iter(&vec![
                KeyValue::new("tag", Value::String("a".to_string())),
                KeyValue::new("tag", Value::String("b".to_string())),
            ])
            .collect();

        assert_eq!(matches, vec![0]);
    }

    /// Inserting while an earlier query result is still alive must not panic,
    /// and that result keeps iterating the snapshot it was built from.
    #[test]
    fn conjunction_index_insert_while_query_result_is_alive() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(Conjunction::new(C0.clone()));

        let assignment = vec![KeyValue::new("age", Value::Integer(3))];
        let held = inverted_index.match_lists_for(&assignment, 1);

        // Shares the posting list for (age, 3) with the index.
        inverted_index.insert(Conjunction::new(C0.clone()));

        let snapshot: Vec<ConjunctionId> = held.collect();
        assert_eq!(snapshot, vec![0], "held result saw a later insert");

        let fresh: Vec<ConjunctionId> =
            inverted_index.match_lists_for(&assignment, 1).collect();
        assert_eq!(fresh, vec![0, 1], "index did not record the insert");
    }

    /// `match_iter` borrows the index immutably, so several queries can be in
    /// flight at once.
    #[test]
    fn conjunction_index_match_iter_takes_shared_borrow() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(Conjunction::new(C0.clone()));

        let assignment = vec![KeyValue::new("age", Value::Integer(3))];
        let first = inverted_index.match_iter(&assignment);
        let second = inverted_index.match_iter(&assignment);

        assert_eq!(first.collect::<Vec<_>>(), vec![0]);
        assert_eq!(second.collect::<Vec<_>>(), vec![0]);
    }

    #[test]
    fn conjunction_index_query_does_not_mutate_the_index() {
        let mut inverted_index = ConjunctionIndex::new();

        inverted_index.insert(Conjunction::new(C1.clone()));
        let before = inverted_index.bucket_count();

        let assignment = vec![KeyValue::new("age", Value::Integer(3))];
        let _ = inverted_index.match_lists_for(&assignment, 0);

        assert_eq!(inverted_index.bucket_count(), before);
    }
}
