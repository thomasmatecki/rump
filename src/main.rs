use std::cmp::Ordering;
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
};

/*
  ██████╗ ██╗   ██╗███╗   ███╗██████╗
  ██╔══██╗██║   ██║████╗ ████║██╔══██╗
  ██████╔╝██║   ██║██╔████╔██║██████╔╝
  ██╔══██╗██║   ██║██║╚██╔╝██║██╔═══╝
  ██║  ██║╚██████╔╝██║ ╚═╝ ██║██║
  ╚═╝  ╚═╝ ╚═════╝ ╚═╝     ╚═╝╚═╝
*/

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
enum Value {
    String(String),
    Integer(i64),
    //    Float(f64),
    //    Boolean(bool),
    //    Set(Vec<Value>),
}
#[derive(Debug, PartialEq, Eq, Hash, Clone)]
enum Operator {
    In,
    NotIn,
    //    LessThan,
    //    GreaterThanOrEqual,
}

impl Ord for Operator {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Operator::In, Operator::NotIn) => Ordering::Greater,
            (Operator::NotIn, Operator::In) => Ordering::Less,
            _ => Ordering::Equal,
        }
    }
}

impl PartialOrd for Operator {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct KeyValue {
    key: String,
    value: Value,
}

type Assignment = Vec<KeyValue>;

#[derive(Debug, Clone)]
struct Term {
    key: String,
    op: Operator,
    values: HashSet<Value>,
}

impl Term {
    fn new(key: &str, op: Operator, values: Vec<Value>) -> Self {
        Self {
            key: key.to_string(),
            op,
            values: values.into_iter().collect(),
        }
    }
}

type Conjunction = Vec<Term>;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    conj_id: usize,
    op: Operator,
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let ordering = self.conj_id.cmp(&other.conj_id);

        if let Ordering::Equal = ordering {
            self.op.cmp(&other.op)
        } else {
            ordering
        }
    }
}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

type PostingList = Vec<Entry>;

#[derive(Debug, Clone)]
struct MatchLine {
    cursor: usize,
    postings: Rc<PostingList>,
}

impl MatchLine {
    fn current_entry(&self) -> Option<&Entry> {
        self.postings.get(self.cursor)
    }

    fn advance(&mut self) {
        self.cursor += 1;
    }
}

#[derive(Debug)]
struct MatchList {
    v: Vec<MatchLine>,
}

impl MatchList {
    fn sort(&mut self) {
        self.v.sort_by(|a, b| {
            let entry_a = a.current_entry();
            let entry_b = b.current_entry();

            entry_a.cmp(&entry_b)
        });
    }

    fn equals_0(&self, s: usize) -> bool {
        if self.v.is_empty() {
            return false;
        }

        let entry_0 = self.conj_s(0);
        let entry_s = self.conj_s(s);

        entry_0 == entry_s
    }

    fn conj_s(&self, s: usize) -> Option<usize> {
        self.v
            .get(s)
            .and_then(|line| line.current_entry())
            .map(|e| e.conj_id)
    }

    fn skip(&mut self, s: usize) {
        if self.v.is_empty() {
            return;
        }

        let target_entry = self.conj_s(s);
        let line_0 = &mut self.v[0];

        while line_0.current_entry().map(|e| e.conj_id) < target_entry {
            line_0.advance();
        }
    }
}
struct InvertedIndex {
    index: HashMap<usize, HashMap<Rc<KeyValue>, Rc<PostingList>>>,
    conjunctions: Vec<Conjunction>,
}

impl InvertedIndex {
    fn insert(&mut self, conjunction: Conjunction) {
        let idx = self.conjunctions.len();

        let size = conjunction
            .iter()
            .filter(|t| matches!(t.op, Operator::In))
            .count();

        let posting_list = self.index.entry(size).or_default();

        for Term { key, op, values } in &conjunction {
            for value in values {
                let kv = Rc::new(KeyValue {
                    key: key.clone(),
                    value: value.clone(),
                });

                let postings = posting_list.entry(Rc::clone(&kv)).or_default();

                Rc::get_mut(postings).unwrap().push(Entry {
                    conj_id: idx,
                    op: op.clone(),
                });
            }
        }

        self.conjunctions.push(conjunction);
    }

    fn match_lists_for(&self, assignment: &Assignment, size: usize) -> MatchList {
        let posting_list = self.index.get(&size);

        MatchList {
            v: assignment
                .iter()
                .filter_map(|kv| posting_list.and_then(|pl| pl.get(kv)))
                .map(|postings| MatchLine {
                    cursor: 0,
                    postings: Rc::clone(postings),
                })
                .collect(),
        }
    }
}

fn main() {
    // age ∈ {3} ∧ state ∈ {NY}
    let c0 = vec![
        Term::new("age", Operator::In, vec![Value::Integer(3)]),
        Term::new("state", Operator::In, vec![Value::String("NY".to_string())]),
    ];

    // age ∈ {3} ∧ gender ∈ {F}
    let c1 = vec![
        Term::new("age", Operator::In, vec![Value::Integer(3)]),
        Term::new("gender", Operator::In, vec![Value::String("F".to_string())]),
    ];

    // age ∈ {3} ∧ gender ∈ {M} ∧ state /∈ {CA} 2
    let c2 = vec![
        Term::new("age", Operator::In, vec![Value::Integer(3)]),
        Term::new("gender", Operator::In, vec![Value::String("M".to_string())]),
        Term::new(
            "state",
            Operator::NotIn,
            vec![Value::String("CA".to_string())],
        ),
    ];

    // c4 state ∈ {CA} ∧ gender ∈ {M}
    let c3 = vec![
        Term::new("state", Operator::In, vec![Value::String("CA".to_string())]),
        Term::new("gender", Operator::In, vec![Value::String("M".to_string())]),
    ];

    // age ∈ {3, 4}
    let c4 = vec![Term::new(
        "age",
        Operator::In,
        vec![Value::Integer(3), Value::Integer(4)],
    )];

    //  state /∈ {CA, NY}
    let c5 = vec![Term::new(
        "state",
        Operator::NotIn,
        vec![
            Value::String("CA".to_string()),
            Value::String("NY".to_string()),
        ],
    )];

    let mut inverted_index = InvertedIndex {
        index: HashMap::new(),
        conjunctions: Vec::new(),
    };

    inverted_index.insert(c0);
    inverted_index.insert(c1);
    inverted_index.insert(c2);
    inverted_index.insert(c3);
    inverted_index.insert(c4);
    inverted_index.insert(c5);

    let assignment = vec![
        KeyValue {
            key: "age".to_string(),
            value: Value::Integer(3),
        },
        KeyValue {
            key: "state".to_string(),
            value: Value::String("CA".to_string()),
        },
        KeyValue {
            key: "gender".to_string(),
            value: Value::String("M".to_string()),
        },
    ];

    let mut match_list = inverted_index.match_lists_for(&assignment, 2);

    match_list.sort();

    if match_list.equals_0(2) {
        println!("Match found for conjunction 0");
    } else {
        match_list.skip(2);
    }

    match_list.sort();

    println!("Match List: {:#?}", match_list);
}
