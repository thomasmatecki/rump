/// An inverted index for assignment to conjunction lookup. Based on the DNF
/// algorithm described in: "Indexing Boolean Expressions"; Proc. 35th Int'l
/// Conf. on Very Large Data Bases (PVLDB) (2009), pp. 37-48
///
/// This is used to quickly find candidate conjunctions that match a given
/// assignment.
use std::{collections::HashMap, rc::Rc};

use crate::match_list::{
    Assignment, KeyValue, MatchLine, MatchList, Operator, PostingEntry,
    PostingList, Term,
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

pub struct InvertedIndex {
    index: HashMap<usize, HashMap<Rc<KeyValue>, Rc<PostingList>>>,
    conjunctions: Vec<Conjunction>,
}

impl InvertedIndex {
    pub fn new() -> Self {
        Self {
            index: HashMap::new(),
            conjunctions: Vec::new(),
        }
    }

    pub fn insert(&mut self, conjunction: Conjunction) {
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

        MatchList::new(size, v)
    }

    pub fn match_iter(self, assignment: &Assignment) {}
}

#[cfg(test)]
mod tests {

    use crate::match_list::Value;

    use super::*;

    #[test]
    fn test_inverted_index_size() {
        let mut inverted_index = InvertedIndex::new();

        let c0 = vec![
            Term::new("age", Operator::In, vec![Value::Integer(3)]),
            Term::new(
                "state",
                Operator::In,
                vec![Value::String("NY".to_string())],
            ),
        ];

        inverted_index.insert(Conjunction::new(c0));

        let assignment = vec![
            KeyValue::new("age", Value::Integer(3)),
            KeyValue::new("state", Value::String("CA".to_string())),
            KeyValue::new("gender", Value::String("M".to_string())),
            KeyValue::new("income", Value::String("High".to_string())),
        ];

        let match_list = inverted_index.match_lists_for(&assignment, 2);

        assert_eq!(match_list.size(), 1);
    }
}
