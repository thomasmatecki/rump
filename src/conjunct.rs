/// An inverted index for assignment to conjunction lookup. Based on the DNF
/// algorithm described in: "Indexing Boolean Expressions"; Proc. 35th Int'l
/// Conf. on Very Large Data Bases (PVLDB) (2009), pp. 37-48
///
/// This is used to quickly find candidate conjunctions that match a given
/// assignment.
use std::{collections::HashMap, rc::Rc};

use crate::match_list::{
    Assignment, ConjunctionId, KeyValue, MatchLine, MatchList, Operator,
    PostingEntry, PostingList, Term,
};

#[derive(Debug, Clone)]
pub struct Conjunction {
    terms: Vec<Term>,
}

impl Conjunction {
    pub fn new(terms: Vec<Term>) -> Self {
        Conjunction { terms }
    }

    pub fn size(&self) -> usize {
        self.terms
            .iter()
            .filter(|t| matches!(t.op, Operator::In))
            .count()
    }
}

impl IntoIterator for Conjunction {
    type Item = Term;

    type IntoIter = std::vec::IntoIter<Term>;

    fn into_iter(self) -> Self::IntoIter {
        self.terms.into_iter()
    }
}
/// An inverted index for conjunctions. This is used to quickly find candidate
/// conjunctions that match a given assignment. The index is organized by the
/// size of the conjunctions, and for each size, it maintains a mapping from
/// key-value pairs to posting lists of conjunction IDs and Operators.
pub struct ConjunctionIndex {
    index: HashMap<usize, HashMap<Rc<KeyValue>, Rc<PostingList>>>,
    conjunctions: Vec<Conjunction>,
}

impl ConjunctionIndex {
    pub fn new() -> Self {
        Self {
            index: HashMap::new(),
            conjunctions: Vec::new(),
        }
    }

    pub fn insert(&mut self, conjunction: Conjunction) -> ConjunctionId {
        let idx = self.conjunctions.len();
        let size = conjunction.size();

        let posting_list = self.index.entry(size).or_default();

        for Term { key, op, values } in &conjunction.terms {
            for value in values {
                let kv = Rc::new(KeyValue::new(key, value.clone()));
                let postings = posting_list.entry(Rc::clone(&kv)).or_default();

                Rc::get_mut(postings)
                    .unwrap()
                    .push(PostingEntry::new(idx, op.clone()));
            }
        }

        self.conjunctions.push(conjunction);

        idx
    }

    pub fn match_lists_for(
        &mut self, // TODO: why mut self? should be &self
        assignment: &Assignment,
        size: usize,
    ) -> MatchList {
        let k_posting_lists = self.index.entry(size).or_default();
        let v = assignment
            .iter()
            .filter_map(|kv| {
                let entries = k_posting_lists.get(kv);
                entries.map(|entries| MatchLine::new(Rc::clone(entries)))
            })
            .collect();

        // Note: No handling for an "Empty" match line.
        MatchList::new(size, v)
    }

    pub fn match_iter(
        &mut self,
        assignment: &Assignment,
    ) -> impl Iterator<Item = ConjunctionId> {
        let i_max = self.index.keys().max().cloned().unwrap_or(0);
        let k_max = assignment.len().min(i_max);

        (0..=k_max).flat_map(|k| self.match_lists_for(assignment, k))
    }
}

#[cfg(test)]
mod tests {

    use crate::match_list::Value;

    use super::*;

    use test_case::test_case;

    use lazy_static::lazy_static;

    lazy_static! {

        // age ∈ {3}
        static ref C0: Vec<Term> = vec![Term::new(
            "age",
            Operator::In,
            vec![Value::Integer(3)],
        )];

        // age ∈ {3} ∧ state ∈ {NY}
        static ref C1: Vec<Term> = vec![
            Term::new("age", Operator::In, vec![Value::Integer(3)]),
            Term::new("state", Operator::In, vec![Value::String("NY".to_string())]),
        ];

        // age ∈ {3} ∧ gender ∈ {F}
        static ref C2: Vec<Term> = vec![
            Term::new("age", Operator::In, vec![Value::Integer(3)]),
            Term::new("gender", Operator::In, vec![Value::String("F".to_string())]),
        ];

        // age ∈ {3} ∧ gender ∈ {M} ∧ state /∈ {CA} 2
        static ref C3: Vec<Term> = vec![
            Term::new("age", Operator::In, vec![Value::Integer(3)]),
            Term::new("gender", Operator::In, vec![Value::String("M".to_string())]),
            Term::new(
                "state",
                Operator::NotIn,
                vec![Value::String("CA".to_string())],
            ),
        ];

        // state ∈ {CA} ∧ gender ∈ {M}
        static ref C4: Vec<Term> = vec![
            Term::new("state", Operator::In, vec![Value::String("CA".to_string())]),
            Term::new("gender", Operator::In, vec![Value::String("M".to_string())]),
        ];

        // age ∈ {3, 4}
        static ref C5: Vec<Term> = vec![Term::new(
            "age",
            Operator::In,
            vec![Value::Integer(3), Value::Integer(4)],
        )];

        //  state /∈ {CA, NY}
        static ref C6: Vec<Term> = vec![Term::new(
            "state",
            Operator::NotIn,
            vec![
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

    #[test_case(0, 1 ; "one match k=0")]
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
}
