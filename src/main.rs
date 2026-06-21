/*
  ██████╗ ██╗   ██╗███╗   ███╗██████╗
  ██╔══██╗██║   ██║████╗ ████║██╔══██╗
  ██████╔╝██║   ██║██╔████╔██║██████╔╝
  ██╔══██╗██║   ██║██║╚██╔╝██║██╔═══╝
  ██║  ██║╚██████╔╝██║ ╚═╝ ██║██║
  ╚═╝  ╚═╝ ╚═════╝ ╚═╝     ╚═╝╚═╝
*/

mod boolean_expr;
mod conjunct;
mod match_list;

use crate::{
    conjunct::{Conjunction, InvertedIndex},
    match_list::{KeyValue, Operator, Term, Value},
};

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

    // state ∈ {CA} ∧ gender ∈ {M}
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

    let mut inverted_index = InvertedIndex::new();

    inverted_index.insert(Conjunction::new(c0));
    inverted_index.insert(Conjunction::new(c1));
    inverted_index.insert(Conjunction::new(c2));
    inverted_index.insert(Conjunction::new(c3));
    inverted_index.insert(Conjunction::new(c4));
    inverted_index.insert(Conjunction::new(c5));

    let assignment = vec![
        KeyValue::new("age", Value::Integer(3)),
        KeyValue::new("state", Value::String("CA".to_string())),
        KeyValue::new("gender", Value::String("M".to_string())),
        KeyValue::new("income", Value::String("High".to_string())),
    ];

    for k in 0..=2 {
        let match_list = inverted_index.match_lists_for(&assignment, k);
        println!("MatchList for k={}: {:?}", k, match_list);

        let output = Vec::from_iter(match_list);

        println!("k={}: {:?}", k, output);
    }
}
