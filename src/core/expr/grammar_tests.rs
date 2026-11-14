//! Parser tests: text through the expression grammar to terms, AST or DNF.

use lalrpop_util::ParseError;

use crate::core::expr::ast::{Tree, types};
use crate::core::expr::error::ExprError;
use crate::core::expr::grammar;
use crate::core::expr::normalize::DisjunctiveNormalForm;
use crate::core::schema::Type;
use crate::core::term::Term;
use crate::core::value::Value;

#[test]
fn parse_num() {
    assert!(grammar::IntParser::new().parse_str("22").is_ok());
}

#[test]
fn parse_str() {
    assert!(grammar::StrParser::new().parse_str("'foo'").is_ok());
}

#[test]
fn parse_str_value() {
    assert_eq!(
        grammar::ValueParser::new().parse_str("'foo'"),
        Ok(Value::String("foo".to_string()))
    );
}

#[test]
fn parse_num_set() {
    assert_eq!(
        grammar::ValueSetParser::new().parse_str("{22}"),
        Ok(vec![Value::Integer(22)])
    );
}

#[test]
fn parse_str_set() {
    assert_eq!(
        grammar::ValueSetParser::new().parse_str("{'foo'}"),
        Ok(vec![Value::from("foo")])
    );
}

#[test]
fn parse_str_set_multiple() {
    assert_eq!(
        grammar::ValueSetParser::new().parse_str("{'foo', 'bar'}"),
        Ok(vec![Value::from("foo"), Value::from("bar")])
    );
}

#[test]
fn parse_field() {
    let s = grammar::FieldParser::new().parse_str("foo");
    assert!(s.is_ok());

    let s = s.unwrap();
    assert_eq!(s, "foo");
}

#[test]
fn parse_in_set_clause() {
    assert_eq!(
        grammar::ClauseParser::new()
            .parse_str("age IN {1,2,3}")
            .map(Term::from),
        Ok(Term::is_in(
            "age",
            vec![Value::Integer(1), Value::Integer(2), Value::Integer(3)]
        ))
    );
}

#[test]
fn parse_not_in_set_clause() {
    assert_eq!(
        grammar::ClauseParser::new()
            .parse_str("age NOT IN {1,2,3}")
            .map(Term::from),
        Ok(Term::not_in(
            "age",
            vec![Value::Integer(1), Value::Integer(2), Value::Integer(3)]
        ))
    );
}

#[test]
fn parse_value_equal_field_clause() {
    assert_eq!(
        grammar::ClauseParser::new()
            .parse_str("3 = age")
            .map(Term::from),
        Ok(Term::is_in("age", vec![Value::Integer(3)]))
    );
}

#[test]
fn parse_value_equal_field_clause_no_whitespace() {
    assert_eq!(
        grammar::ClauseParser::new()
            .parse_str("3=age")
            .map(Term::from),
        Ok(Term::is_in("age", vec![Value::Integer(3)]))
    );
}

#[test]
fn parse_field_equal_value_clause() {
    assert_eq!(
        grammar::ClauseParser::new()
            .parse_str("age=3")
            .map(Term::from),
        Ok(Term::is_in("age", vec![Value::Integer(3)]))
    );
}

#[test]
fn parse_field_not_equal_value_clause() {
    assert_eq!(
        grammar::ClauseParser::new()
            .parse_str("age!=3")
            .map(Term::from),
        Ok(Term::not_in("age", vec![Value::Integer(3)]))
    );
}

#[test]
fn parse_set_not_equal_field_clause() {
    // The field is moved to the left whichever side it was written on.
    assert_eq!(
        grammar::ClauseParser::new()
            .parse_str("{3, 4} != age")
            .map(Term::from),
        Ok(Term::not_in(
            "age",
            vec![Value::Integer(3), Value::Integer(4)]
        ))
    );
}

#[test]
fn parse_value_not_equal_field_clause() {
    assert_eq!(
        grammar::ClauseParser::new()
            .parse_str("3!=age")
            .map(Term::from),
        Ok(Term::not_in("age", vec![Value::Integer(3)]))
    );
}

#[test]
fn parse_not_field_equal_value_clause() {
    // `NOT` is an expression-level prefix, not a clause rule: it wraps the
    // term in `Not` and leaves cancellation to normalization.
    let s = grammar::ExprParser::new().parse_str("NOT age=3");
    assert!(s.is_ok());

    assert_eq!(
        s.unwrap(),
        Tree::Not(Box::new(Tree::Term(Term::is_in(
            "age",
            vec![Value::Integer(3)],
        ))))
    );
}

#[test]
fn parse_not_field_not_equal_value_clause() {
    // The parser no longer cancels the double negation; it produces
    // `Not(age NOT IN {3})` and normalization collapses it later.
    let s = grammar::ExprParser::new().parse_str("NOT age!=3");
    assert!(s.is_ok());

    assert_eq!(
        s.unwrap(),
        Tree::Not(Box::new(Tree::Term(Term::not_in(
            "age",
            vec![Value::Integer(3)],
        ))))
    );
}

fn term(key: &str, v: i64) -> Tree {
    Tree::Term(Term::is_in(key, vec![Value::Integer(v)]))
}

#[test]
fn parse_and_of_clauses() {
    let s = grammar::ExprParser::new().parse_str("age=1 AND weight=2");
    assert_eq!(
        s.unwrap(),
        Tree::And(vec![term("age", 1), term("weight", 2),])
    );
}

#[test]
fn parse_or_of_clauses() {
    let s = grammar::ExprParser::new().parse_str("age=1 OR weight=2");
    assert_eq!(
        s.unwrap(),
        Tree::Or(vec![term("age", 1), term("weight", 2),])
    );
}

#[test]
fn parse_and_binds_tighter_than_or() {
    // a OR b AND c  ==  a OR (b AND c)
    let s =
        grammar::ExprParser::new().parse_str("age=1 OR weight=2 AND height=3");
    assert_eq!(
        s.unwrap(),
        Tree::Or(vec![
            term("age", 1),
            Tree::And(vec![term("weight", 2), term("height", 3),]),
        ])
    );
}

#[test]
fn parse_chains_into_one_nary_node() {
    let s = grammar::ExprParser::new().parse_str("age=1 OR age=2 OR age=3");
    assert_eq!(
        s.unwrap(),
        Tree::Or(vec![term("age", 1), term("age", 2), term("age", 3)])
    );

    let s = grammar::ExprParser::new().parse_str("age=1 AND age=2 AND age=3");
    assert_eq!(
        s.unwrap(),
        Tree::And(vec![term("age", 1), term("age", 2), term("age", 3)])
    );
}

#[test]
fn parse_parens_override_precedence() {
    // (a OR b) AND c  groups the OR first
    let s = grammar::ExprParser::new()
        .parse_str("(age=1 OR weight=2) AND height=3");
    assert_eq!(
        s.unwrap(),
        Tree::And(vec![
            Tree::Or(vec![term("age", 1), term("weight", 2),]),
            term("height", 3),
        ])
    );
}

#[test]
fn parse_not_applies_to_parenthesized_group() {
    let s = grammar::ExprParser::new().parse_str("NOT (age=1 AND weight=2)");
    assert_eq!(
        s.unwrap(),
        Tree::Not(Box::new(Tree::And(
            vec![term("age", 1), term("weight", 2),]
        )))
    );
}

#[test]
fn parse_field_equal_set_clause() {
    assert_eq!(
        grammar::ClauseParser::new()
            .parse_str("event_ids={42,23,235}")
            .map(Term::from),
        Ok(Term::is_in(
            "event_ids",
            vec![Value::Integer(42), Value::Integer(23), Value::Integer(235)]
        ))
    );
}

#[test]
fn parse_field_equal_set_clause_with_whitespace() {
    assert_eq!(
        grammar::ClauseParser::new()
            .parse_str("event_ids = {42,23,235}")
            .map(Term::from),
        Ok(Term::is_in(
            "event_ids",
            vec![Value::Integer(42), Value::Integer(23), Value::Integer(235)]
        ))
    );
}

#[test]
fn parse_in_set_expression() {
    let s = grammar::ExprParser::new()
        .parse_str("event_id IN {'purchase','visit','checkout'}");
    assert!(s.is_ok());

    let s = s.unwrap();
    assert_eq!(
        s,
        Tree::Term(Term::is_in(
            "event_id",
            vec![
                Value::String("purchase".to_string()),
                Value::String("visit".to_string()),
                Value::String("checkout".to_string()),
            ]
        ))
    );
}

#[test]
fn parse_equal_and_in_set_expression() {
    let s = grammar::ExprParser::new()
        .parse_str("age=3 AND event_id IN {'purchase','visit','checkout'}");
    assert!(s.is_ok());

    let s = s.unwrap();
    assert_eq!(
        s,
        Tree::And(vec![
            term("age", 3),
            Tree::Term(Term::is_in(
                "event_id",
                vec![
                    Value::String("purchase".to_string()),
                    Value::String("visit".to_string()),
                    Value::String("checkout".to_string()),
                ]
            )),
        ])
    );
}

#[test]
fn parse_equal_or_in_set_expression() {
    let s = grammar::ExprParser::new()
        .parse_str("age=3 OR event_id IN {'purchase','visit','checkout'}");
    assert!(s.is_ok());

    let s = s.unwrap();
    assert_eq!(
        s,
        Tree::Or(vec![
            term("age", 3),
            Tree::Term(Term::is_in(
                "event_id",
                vec![
                    Value::String("purchase".to_string()),
                    Value::String("visit".to_string()),
                    Value::String("checkout".to_string()),
                ]
            )),
        ])
    );
}

#[test]
fn parse_equal_or_and_expression() {
    let s = grammar::ExprParser::new().parse_str(
        "age=3 OR age=4 AND event_id IN {'purchase','visit','checkout'}",
    );
    assert!(s.is_ok());

    let s = s.unwrap();
    assert_eq!(
        s,
        Tree::Or(vec![
            term("age", 3),
            Tree::And(vec![
                term("age", 4),
                Tree::Term(Term::is_in(
                    "event_id",
                    vec![
                        Value::String("purchase".to_string()),
                        Value::String("visit".to_string()),
                        Value::String("checkout".to_string()),
                    ]
                )),
            ]),
        ])
    );
}
#[test]
fn parse_grouped_or_and_expression() {
    let s = grammar::ExprParser::new().parse_str(
        "(age=3 OR age=4) AND event_id IN {'purchase','visit','checkout'}",
    );
    assert!(s.is_ok());

    let s = s.unwrap();
    assert_eq!(
        s,
        Tree::And(vec![
            Tree::Or(vec![term("age", 3), term("age", 4),]),
            Tree::Term(Term::is_in(
                "event_id",
                vec![
                    Value::String("purchase".to_string()),
                    Value::String("visit".to_string()),
                    Value::String("checkout".to_string()),
                ]
            )),
        ])
    );
}

#[test]
fn parse_and_or_expression() {
    let s = grammar::ExprParser::new().parse_str(
        "age=3 AND event_id IN {'purchase','visit','checkout'} OR age=4",
    );
    assert!(s.is_ok());
    let s = s.unwrap();
    assert_eq!(
        s,
        Tree::Or(vec![
            Tree::And(vec![
                term("age", 3),
                Tree::Term(Term::is_in(
                    "event_id",
                    vec![
                        Value::String("purchase".to_string()),
                        Value::String("visit".to_string()),
                        Value::String("checkout".to_string()),
                    ]
                )),
            ]),
            term("age", 4),
        ])
    );
}

#[test]
fn parse_integer_overflow_is_an_error_not_a_panic() {
    let s = grammar::ExprParser::new().parse_str("age = 99999999999999999999");
    assert!(matches!(
        s,
        Err(ParseError::User { error: ExprError::IntegerOverflow(ref lit) })
            if lit == "99999999999999999999"
    ));
}

#[test]
fn parse_field_equal_field_is_an_error_not_a_panic() {
    let s = grammar::ExprParser::new().parse_str("age = state");
    assert_eq!(
        s.unwrap_err(),
        ParseError::User {
            error: ExprError::TwoFields("age = state".to_string())
        }
    );
}

#[test]
fn parse_scalar_equal_scalar_is_an_error_not_a_panic() {
    let s = grammar::ExprParser::new().parse_str("3 = 4");
    assert_eq!(
        s.unwrap_err(),
        ParseError::User {
            error: ExprError::NoField("3 = 4".to_string())
        }
    );
}

#[test]
fn parse_set_equal_set_is_an_error() {
    let s = grammar::ExprParser::new().parse_str("{3} != {4, 5}");
    assert_eq!(
        s.unwrap_err(),
        ParseError::User {
            error: ExprError::NoField("{3} != {4, 5}".to_string())
        }
    );
}

#[test]
fn parse_error_inside_larger_expression_propagates() {
    let s =
        grammar::ExprParser::new().parse_str("age = 3 AND (3 = 4 OR x = 1)");
    assert_eq!(
        s.unwrap_err(),
        ParseError::User {
            error: ExprError::NoField("3 = 4".to_string())
        }
    );
}

// ---- Text to DNF ------------------------------------------------------

#[test]
fn normalize_grouped_or_and_expression_to_dnf() {
    let s = "(age=3 OR age=4) AND event_id IN {'purchase','visit','checkout'}";
    let expr = grammar::ExprParser::new().parse_str(s);

    let dnf = DisjunctiveNormalForm::try_from(expr.unwrap()).unwrap();

    print!("{:?}", dnf);

    assert_eq!(dnf.len(), 2);
}

/// A long chain is one n-ary node, so neither parsing, normalizing nor
/// dropping it recurses once per clause.
#[test]
fn long_or_chain_does_not_overflow_the_stack() {
    let s = (0..5_000)
        .map(|i| format!("age={i}"))
        .collect::<Vec<_>>()
        .join(" OR ");
    let expr = grammar::ExprParser::new().parse_str(&s).unwrap();

    let dnf = DisjunctiveNormalForm::try_from(expr).unwrap();

    assert_eq!(dnf.len(), 5_000);
}

// ---- Known defects ----------------------------------------------------

/// TODO(#4): the `Int` terminal is `[0-9]+`, so a negative literal
/// does not lex.
#[test]
#[ignore = "#4"]
fn parse_negative_integer_literal() {
    let s = grammar::ExprParser::new().parse_str("age = -3");
    assert_eq!(s.unwrap(), term("age", -3));
}

/// TODO(#4): the README advertises `age>=3`, but the grammar has no
/// ordering comparison operators.
#[test]
#[ignore = "#4"]
fn parse_greater_than_or_equal_clause() {
    let s = grammar::ExprParser::new().parse_str("age >= 3");
    assert!(s.is_ok());
}

/// TODO(#4): likewise for a bounded range, `age>20 AND age<30`.
#[test]
#[ignore = "#4"]
fn parse_range_expression() {
    let s = grammar::ExprParser::new().parse_str("age > 20 AND age < 30");
    assert!(s.is_ok());
}

#[test]
fn parse_collects_attributes_with_their_types() {
    let s = grammar::ExprParser::new()
        .parse_str("NOT (state='NY' AND age=1) OR age IN {2, 3}")
        .unwrap();
    assert_eq!(types(&s), [("age", Type::Integer), ("state", Type::String)]);
}

#[test]
fn parse_rejects_an_attribute_without_values() {
    let e = grammar::ExprParser::new().parse_str("a=1 AND b IN {}");
    assert_eq!(
        e.unwrap_err(),
        ParseError::User {
            error: ExprError::NoValues("b".to_string())
        }
    );
}

#[test]
fn parse_rejects_an_attribute_of_both_types() {
    let e = grammar::ExprParser::new().parse_str("a=1 OR a='x'");
    assert_eq!(
        e.unwrap_err(),
        ParseError::User {
            error: ExprError::MixedTypes("a".to_string())
        }
    );
}
