use crate::boolean_expr::BooleanExpr;
use crate::match_list::{Operator as TermOp, Term, Value};

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum Scalar {
    String(String),
    Integer(i64),
    //    Float(f64),
    //    Boolean(bool),
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum Operand {
    Scalar(Scalar),
    Set(Vec<Scalar>),
    Field(String),
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum Operator {
    In,
    NotIn,
    Eq,
    NotEq,
}

pub struct Clause {
    pub lhs: Operand,
    pub op: Operator,
    pub rhs: Operand,
}

impl From<Scalar> for Value {
    fn from(s: Scalar) -> Self {
        match s {
            Scalar::String(s) => Value::String(s),
            Scalar::Integer(i) => Value::Integer(i),
        }
    }
}

impl From<Clause> for BooleanExpr {
    /// Lowers a parsed [`Clause`] (`Operand op Operand`) into a
    /// [`BooleanExpr::Term`]. A term is always keyed by a field with `In` /
    /// `NotIn` semantics, so equality is rewritten as membership in a
    /// single-element set and the field is normalized to the left-hand side
    /// regardless of the order it was written in.
    ///
    /// # Panics
    ///
    /// Panics if the clause does not reference exactly one field paired with a
    /// scalar or set (e.g. `1 = 2` or `x = y`), which cannot form a valid term.
    fn from(c: Clause) -> Self {
        let (key, values, negated) = match (c.lhs, c.op, c.rhs) {
            // field IN {..} / field NOT IN {..}
            (Operand::Field(f), Operator::In, Operand::Set(vs)) => {
                (f, vs, false)
            }
            (Operand::Field(f), Operator::NotIn, Operand::Set(vs)) => {
                (f, vs, true)
            }
            // field = {..} / field != {..}
            (Operand::Field(f), op, Operand::Set(vs))
            | (Operand::Set(vs), op, Operand::Field(f)) => {
                (f, vs, matches!(op, Operator::NotEq | Operator::NotIn))
            }
            // field = scalar / scalar = field (and the != variants)
            (Operand::Field(f), op, Operand::Scalar(s))
            | (Operand::Scalar(s), op, Operand::Field(f)) => {
                (f, vec![s], matches!(op, Operator::NotEq | Operator::NotIn))
            }
            (lhs, op, rhs) => panic!(
                "clause {:?} {:?} {:?} does not reference a field paired with a value",
                lhs, op, rhs
            ),
        };

        let op = if negated { TermOp::NotIn } else { TermOp::In };
        let values = values.into_iter().map(Value::from).collect();
        BooleanExpr::Term(Term::new(&key, op, values))
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    use crate::boolean_expr::grammar;

    #[test]
    fn parse_num() {
        assert!(grammar::IntParser::new().parse("22").is_ok());
    }

    #[test]
    fn parse_str() {
        assert!(grammar::StrParser::new().parse("'foo'").is_ok());
    }

    #[test]
    fn parse_str_value() {
        assert!(grammar::ScalarParser::new().parse("'foo'").is_ok());
    }

    #[test]
    fn parse_num_set() {
        let s = grammar::ScalarSetParser::new().parse("{22}");
        assert!(s.is_ok());

        let s = s.unwrap();
        assert_eq!(s.len(), 1);
        assert!(s.contains(&Scalar::Integer(22)));
    }

    #[test]
    fn parse_str_set() {
        let s = grammar::ScalarSetParser::new().parse("{'foo'}");
        assert!(s.is_ok());

        let s = s.unwrap();
        assert_eq!(s.len(), 1);
        assert!(s.contains(&Scalar::String("foo".to_string())));
    }

    #[test]
    fn parse_str_set_multiple() {
        let s = grammar::ScalarSetParser::new().parse("{'foo', 'bar'}");
        assert!(s.is_ok());

        let s = s.unwrap();
        assert_eq!(s.len(), 2);
        assert!(s.contains(&Scalar::String("foo".to_string())));
        assert!(s.contains(&Scalar::String("bar".to_string())));
    }

    #[test]
    fn parse_field() {
        let s = grammar::FieldParser::new().parse("foo");
        assert!(s.is_ok());

        let s = s.unwrap();
        assert_eq!(s, "foo".to_string());
    }

    #[test]
    fn parse_in_set_clause() {
        let s = grammar::ClauseParser::new().parse("age IN {1,2,3}");
        assert!(s.is_ok());

        let s = s.unwrap();

        assert_eq!(s.lhs, Operand::Field("age".to_string()));
        assert_eq!(s.op, Operator::In);
        assert_eq!(
            s.rhs,
            Operand::Set(vec![
                Scalar::Integer(1),
                Scalar::Integer(2),
                Scalar::Integer(3),
            ])
        );
    }

    #[test]
    fn parse_not_in_set_clause() {
        let s = grammar::ClauseParser::new().parse("age NOT IN {1,2,3}");
        assert!(s.is_ok());

        let s = s.unwrap();

        assert_eq!(s.lhs, Operand::Field("age".to_string()));
        assert_eq!(s.op, Operator::NotIn);
        assert_eq!(
            s.rhs,
            Operand::Set(vec![
                Scalar::Integer(1),
                Scalar::Integer(2),
                Scalar::Integer(3),
            ])
        );
    }

    #[test]
    fn parse_value_equal_field_clause() {
        let s = grammar::ClauseParser::new().parse("3 = age");
        assert!(s.is_ok());

        let s = s.unwrap();

        assert_eq!(s.lhs, Operand::Scalar(Scalar::Integer(3)));
        assert_eq!(s.op, Operator::Eq);
        assert_eq!(s.rhs, Operand::Field("age".to_string()));
    }

    #[test]
    fn parse_value_equal_field_clause_no_whitespace() {
        let s = grammar::ClauseParser::new().parse("3=age");
        assert!(s.is_ok());

        let s = s.unwrap();

        assert_eq!(s.lhs, Operand::Scalar(Scalar::Integer(3)));
        assert_eq!(s.op, Operator::Eq);
        assert_eq!(s.rhs, Operand::Field("age".to_string()));
    }

    #[test]
    fn parse_field_equal_value_clause() {
        let s = grammar::ClauseParser::new().parse("age=3");
        assert!(s.is_ok());

        let s = s.unwrap();

        assert_eq!(s.lhs, Operand::Field("age".to_string()));
        assert_eq!(s.op, Operator::Eq);
        assert_eq!(s.rhs, Operand::Scalar(Scalar::Integer(3)));
    }

    #[test]
    fn parse_field_not_equal_value_clause() {
        let s = grammar::ClauseParser::new().parse("age!=3");
        assert!(s.is_ok());

        let s = s.unwrap();

        assert_eq!(s.lhs, Operand::Field("age".to_string()));
        assert_eq!(s.op, Operator::NotEq);
        assert_eq!(s.rhs, Operand::Scalar(Scalar::Integer(3)));
    }

    #[test]
    fn parse_value_not_equal_field_clause() {
        let s = grammar::ClauseParser::new().parse("3!=age");
        assert!(s.is_ok());

        let s = s.unwrap();

        assert_eq!(s.lhs, Operand::Scalar(Scalar::Integer(3)));
        assert_eq!(s.op, Operator::NotEq);
        assert_eq!(s.rhs, Operand::Field("age".to_string()));
    }

    #[test]
    fn parse_not_field_equal_value_clause() {
        // `NOT` is now an expression-level prefix, not a clause rule: it wraps
        // the lowered term in `Not` and leaves cancellation to normalization.
        let s = grammar::ExprParser::new().parse("NOT age=3");
        assert!(s.is_ok());

        assert_eq!(
            s.unwrap(),
            BooleanExpr::Not(Box::new(BooleanExpr::Term(Term::new(
                "age",
                TermOp::In,
                vec![Value::Integer(3)],
            ))))
        );
    }

    #[test]
    fn parse_not_field_not_equal_value_clause() {
        // The parser no longer cancels the double negation; it produces
        // `Not(age NOT IN {3})` and normalization collapses it later.
        let s = grammar::ExprParser::new().parse("NOT age!=3");
        assert!(s.is_ok());

        assert_eq!(
            s.unwrap(),
            BooleanExpr::Not(Box::new(BooleanExpr::Term(Term::new(
                "age",
                TermOp::NotIn,
                vec![Value::Integer(3)],
            ))))
        );
    }

    fn term(key: &str, op: TermOp, v: i64) -> BooleanExpr {
        BooleanExpr::Term(Term::new(key, op, vec![Value::Integer(v)]))
    }

    #[test]
    fn parse_and_of_clauses() {
        let s = grammar::ExprParser::new().parse("age=1 AND weight=2");
        assert_eq!(
            s.unwrap(),
            BooleanExpr::And(vec![
                term("age", TermOp::In, 1),
                term("weight", TermOp::In, 2),
            ])
        );
    }

    #[test]
    fn parse_or_of_clauses() {
        let s = grammar::ExprParser::new().parse("age=1 OR weight=2");
        assert_eq!(
            s.unwrap(),
            BooleanExpr::Or(vec![
                term("age", TermOp::In, 1),
                term("weight", TermOp::In, 2),
            ])
        );
    }

    #[test]
    fn parse_and_binds_tighter_than_or() {
        // a OR b AND c  ==  a OR (b AND c)
        let s =
            grammar::ExprParser::new().parse("age=1 OR weight=2 AND height=3");
        assert_eq!(
            s.unwrap(),
            BooleanExpr::Or(vec![
                term("age", TermOp::In, 1),
                BooleanExpr::And(vec![
                    term("weight", TermOp::In, 2),
                    term("height", TermOp::In, 3),
                ]),
            ])
        );
    }

    #[test]
    fn parse_parens_override_precedence() {
        // (a OR b) AND c  groups the OR first
        let s = grammar::ExprParser::new()
            .parse("(age=1 OR weight=2) AND height=3");
        assert_eq!(
            s.unwrap(),
            BooleanExpr::And(vec![
                BooleanExpr::Or(vec![
                    term("age", TermOp::In, 1),
                    term("weight", TermOp::In, 2),
                ]),
                term("height", TermOp::In, 3),
            ])
        );
    }

    #[test]
    fn parse_not_applies_to_parenthesized_group() {
        let s = grammar::ExprParser::new().parse("NOT (age=1 AND weight=2)");
        assert_eq!(
            s.unwrap(),
            BooleanExpr::Not(Box::new(BooleanExpr::And(vec![
                term("age", TermOp::In, 1),
                term("weight", TermOp::In, 2),
            ])))
        );
    }

    #[test]
    fn parse_field_equal_set_clause() {
        let s = grammar::ClauseParser::new().parse("event_ids={42,23,235}");
        assert!(s.is_ok());

        let s = s.unwrap();
        // Double negation cancels out.
        assert_eq!(s.lhs, Operand::Field("event_ids".to_string()));
        assert_eq!(s.op, Operator::Eq);

        assert_eq!(
            s.rhs,
            Operand::Set(vec![
                Scalar::Integer(42),
                Scalar::Integer(23),
                Scalar::Integer(235),
            ])
        );
    }

    #[test]
    fn parse_field_equal_set_clause_with_whitespace() {
        let s = grammar::ClauseParser::new().parse("event_ids = {42,23,235}");
        assert!(s.is_ok());

        let s = s.unwrap();
        // Double negation cancels out.
        assert_eq!(s.lhs, Operand::Field("event_ids".to_string()));
        assert_eq!(s.op, Operator::Eq);

        assert_eq!(
            s.rhs,
            Operand::Set(vec![
                Scalar::Integer(42),
                Scalar::Integer(23),
                Scalar::Integer(235),
            ])
        );
    }

    #[test]
    fn parse_in_set_expression() {
        let s = grammar::ExprParser::new()
            .parse("event_id IN {'purchase','visit','checkout'}");
        assert!(s.is_ok());

        let s = s.unwrap();
        assert_eq!(
            s,
            BooleanExpr::Term(Term::new(
                "event_id",
                TermOp::In,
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
            .parse("age=3 AND event_id IN {'purchase','visit','checkout'}");
        assert!(s.is_ok());

        let s = s.unwrap();
        assert_eq!(
            s,
            BooleanExpr::And(vec![
                term("age", TermOp::In, 3),
                BooleanExpr::Term(Term::new(
                    "event_id",
                    TermOp::In,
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
            .parse("age=3 OR event_id IN {'purchase','visit','checkout'}");
        assert!(s.is_ok());

        let s = s.unwrap();
        assert_eq!(
            s,
            BooleanExpr::Or(vec![
                term("age", TermOp::In, 3),
                BooleanExpr::Term(Term::new(
                    "event_id",
                    TermOp::In,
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
        let s = grammar::ExprParser::new().parse(
            "age=3 OR age=4 AND event_id IN {'purchase','visit','checkout'}",
        );
        assert!(s.is_ok());

        let s = s.unwrap();
        assert_eq!(
            s,
            BooleanExpr::Or(vec![
                term("age", TermOp::In, 3),
                BooleanExpr::And(vec![
                    term("age", TermOp::In, 4),
                    BooleanExpr::Term(Term::new(
                        "event_id",
                        TermOp::In,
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
        let s = grammar::ExprParser::new().parse(
            "(age=3 OR age=4) AND event_id IN {'purchase','visit','checkout'}",
        );
        assert!(s.is_ok());

        let s = s.unwrap();
        assert_eq!(
            s,
            BooleanExpr::And(vec![
                BooleanExpr::Or(vec![
                    term("age", TermOp::In, 3),
                    term("age", TermOp::In, 4),
                ]),
                BooleanExpr::Term(Term::new(
                    "event_id",
                    TermOp::In,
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
        let s = grammar::ExprParser::new().parse(
            "age=3 AND event_id IN {'purchase','visit','checkout'} OR age=4",
        );
        assert!(s.is_ok());
        let s = s.unwrap();
        assert_eq!(
            s,
            BooleanExpr::Or(vec![
                BooleanExpr::And(vec![
                    term("age", TermOp::In, 3),
                    BooleanExpr::Term(Term::new(
                        "event_id",
                        TermOp::In,
                        vec![
                            Value::String("purchase".to_string()),
                            Value::String("visit".to_string()),
                            Value::String("checkout".to_string()),
                        ]
                    )),
                ]),
                term("age", TermOp::In, 4),
            ])
        );
    }
}
