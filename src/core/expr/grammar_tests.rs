//! Parser tests: text through the expression grammar to terms, AST or DNF.

use lalrpop_util::ParseError;

use crate::core::decimal::{Decimal, DecimalError, ScaleError};
use crate::core::expr::ast::Tree;
use crate::core::expr::error::ExprError;
use crate::core::expr::grammar;
use crate::core::expr::normalize::DisjunctiveNormalForm;
use crate::core::schema::Type;
use crate::core::term::{Interval, Term, Unscalable};
use crate::core::value::Value;

#[test]
fn parse_in_set_clause() {
    assert_eq!(
        grammar::ClauseParser::new().parse_str("age IN {1,2,3}"),
        Ok(Term::is_in(
            "age",
            vec![Value::Integer(1), Value::Integer(2), Value::Integer(3)]
        ))
    );
}

#[test]
fn parse_not_in_set_clause() {
    assert_eq!(
        grammar::ClauseParser::new().parse_str("age NOT IN {1,2,3}"),
        Ok(Term::not_in(
            "age",
            vec![Value::Integer(1), Value::Integer(2), Value::Integer(3)]
        ))
    );
}

#[test]
fn parse_value_equal_field_clause() {
    assert_eq!(
        grammar::ClauseParser::new().parse_str("3 = age"),
        Ok(Term::is_in("age", vec![Value::Integer(3)]))
    );
}

#[test]
fn parse_value_equal_field_clause_no_whitespace() {
    assert_eq!(
        grammar::ClauseParser::new().parse_str("3=age"),
        Ok(Term::is_in("age", vec![Value::Integer(3)]))
    );
}

#[test]
fn parse_field_equal_value_clause() {
    assert_eq!(
        grammar::ClauseParser::new().parse_str("age=3"),
        Ok(Term::is_in("age", vec![Value::Integer(3)]))
    );
}

#[test]
fn parse_field_not_equal_value_clause() {
    assert_eq!(
        grammar::ClauseParser::new().parse_str("age!=3"),
        Ok(Term::not_in("age", vec![Value::Integer(3)]))
    );
}

#[test]
fn parse_set_not_equal_field_clause() {
    // The field is moved to the left whichever side it was written on.
    assert_eq!(
        grammar::ClauseParser::new().parse_str("{3, 4} != age"),
        Ok(Term::not_in(
            "age",
            vec![Value::Integer(3), Value::Integer(4)]
        ))
    );
}

#[test]
fn parse_value_not_equal_field_clause() {
    assert_eq!(
        grammar::ClauseParser::new().parse_str("3!=age"),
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
        grammar::ClauseParser::new().parse_str("event_ids={42,23,235}"),
        Ok(Term::is_in(
            "event_ids",
            vec![Value::Integer(42), Value::Integer(23), Value::Integer(235)]
        ))
    );
}

#[test]
fn parse_field_equal_set_clause_with_whitespace() {
    assert_eq!(
        grammar::ClauseParser::new().parse_str("event_ids = {42,23,235}"),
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
fn parse_negative_integer_literal() {
    let s = grammar::ExprParser::new().parse_str("age = -3");
    assert_eq!(s.unwrap(), term("age", -3));
}

#[test]
fn parse_i64_min_literal() {
    let s = grammar::ExprParser::new().parse_str("age = -9223372036854775808");
    assert_eq!(s.unwrap(), term("age", i64::MIN));
}

#[test]
fn parse_negative_integer_overflow_keeps_the_sign() {
    let s = grammar::ExprParser::new().parse_str("age = -9223372036854775809");
    assert!(matches!(
        s,
        Err(ParseError::User { error: ExprError::IntegerOverflow(ref lit) })
            if lit == "-9223372036854775809"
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

// ---- Ordering comparisons -------------------------------------------

/// `key ∈ [lo, hi]`.
fn range(key: &str, lo: i64, hi: i64) -> Term {
    let mut term = Term::is_in(key, vec![]);
    term.ranges.push(Interval::new(lo, hi).unwrap());
    term
}

/// `term` as an integer field stores it: a strict comparison's open end
/// closed.
fn on_integers(term: Term) -> Term {
    term.bind(Type::Integer).unwrap()
}

#[test]
fn parse_ordering_comparisons_as_ranges() {
    let cases = [
        ("age > 20", 21, i64::MAX),
        ("age >= 20", 20, i64::MAX),
        ("age < 20", i64::MIN, 19),
        ("age <= 20", i64::MIN, 20),
        ("age > -3", -2, i64::MAX),
        // Mirrored: the field ends up on the left.
        ("20 < age", 21, i64::MAX),
        ("20 >= age", i64::MIN, 20),
    ];
    for (text, lo, hi) in cases {
        assert_eq!(
            grammar::ClauseParser::new()
                .parse_str(text)
                .map(on_integers),
            Ok(range("age", lo, hi)),
            "{text}"
        );
    }
}

/// A decimal field's type, at `scale` places.
fn dec(scale: u8) -> Type {
    Type::Decimal { scale }
}

/// A strict comparison keeps its bound as written until the field's type
/// is known: on a decimal field, `age > 20` admits `20.5`.
#[test]
fn a_strict_comparison_keeps_its_bound() {
    let parse = |text| grammar::ClauseParser::new().parse_str(text).unwrap();
    assert_eq!(parse("age > 20").to_string(), "age ∈ (20, +∞)");
    assert_eq!(parse("age < 20").to_string(), "age ∈ (-∞, 20)");
    assert_eq!(parse("age >= 20").to_string(), "age ∈ [20, +∞)");
    let units = |lo, hi| range("age", lo, hi);
    assert_eq!(
        parse("age > 20").bind(dec(6)),
        Ok(units(20_000_001, i64::MAX))
    );
    assert_eq!(parse("age > 20").bind(dec(2)), Ok(units(2001, i64::MAX)));
    assert_eq!(parse("age < 20").bind(dec(2)), Ok(units(i64::MIN, 1999)));
    assert_eq!(
        parse("age BETWEEN 1 AND 2").bind(dec(3)),
        Ok(units(1000, 2000))
    );
    // On an integer field, as written: open ends are already one past.
    assert_eq!(
        parse("age > 20").bind(Type::Integer),
        Ok(units(21, i64::MAX))
    );
}

/// A decimal bound is kept as written, and binding rounds it to the
/// field's scale the way that keeps the comparison's meaning.
#[test]
fn parse_decimal_comparisons() {
    let cases = [
        ("price > 9.5", 2, 951, i64::MAX),
        ("price >= 9.5", 2, 950, i64::MAX),
        ("price < 9.99", 2, i64::MIN, 998),
        ("price <= -0.25", 2, i64::MIN, -25),
        ("price > 9.5", 6, 9_500_001, i64::MAX),
        // More places than the field: `< 1.005` is `<= 1.00`, and
        // `>= 1.005` is `>= 1.01`.
        ("price < 1.005", 2, i64::MIN, 100),
        ("price <= 1.005", 2, i64::MIN, 100),
        ("price > 1.005", 2, 101, i64::MAX),
        ("price >= 1.005", 2, 101, i64::MAX),
        ("price > -1.005", 2, -100, i64::MAX),
        ("price < -1.005", 2, i64::MIN, -101),
        ("price BETWEEN 9.99 AND 10.01", 2, 999, 1001),
        // Rounded inward at both ends.
        ("price BETWEEN 1.005 AND 2.005", 2, 101, 200),
        ("price BETWEEN -2.005 AND -1.005", 2, -200, -101),
        // An integer at one end of a decimal `BETWEEN` is a decimal too.
        ("price BETWEEN 9 AND 9.5", 1, 90, 95),
    ];
    for (text, scale, lo, hi) in cases {
        let term = grammar::ClauseParser::new().parse_str(text).unwrap();
        assert_eq!(term.bind(dec(scale)), Ok(range("price", lo, hi)), "{text}");
    }
}

/// A decimal bound's type is a decimal of its places, which a new field
/// takes as its scale.
#[test]
fn a_decimal_comparison_has_its_places_as_its_type() {
    let ty = |text| grammar::ClauseParser::new().parse_str(text).unwrap().ty();
    assert_eq!(ty("price > 9.5"), Ok(Some(dec(1))));
    assert_eq!(ty("price < 9.50"), Ok(Some(dec(2))));
    assert_eq!(ty("price BETWEEN 9 AND 9.75"), Ok(Some(dec(2))));
    assert_eq!(ty("price BETWEEN 9.125 AND 9.5"), Ok(Some(dec(3))));
}

#[test]
fn parse_decimal_values() {
    let parse = |text| grammar::ClauseParser::new().parse_str(text);
    let d = |text| Value::Decimal(Decimal::parse(text).unwrap());
    assert_eq!(
        parse("price IN {12.5, -0.25, 10}"),
        Ok(Term::is_in(
            "price",
            vec![
                d("12.5"),
                d("-0.25"),
                // An integer among decimals is one too.
                Value::Decimal(Decimal::from_integer(10)),
            ]
        ))
    );
    let term = parse("price IN {12.5, 10}").unwrap();
    assert_eq!(term.ty(), Ok(Some(dec(1))));
    assert_eq!(
        term.bind(dec(2)).unwrap().values,
        [Value::Integer(1250), Value::Integer(1000)]
    );
}

/// A value must be exact at the field's scale: no value of the field can
/// equal one with a nonzero digit past it. That's a binding error, since
/// only the field knows its scale; trailing zeros are fine.
#[test]
fn a_decimal_past_the_fields_scale_is_an_error_in_a_set() {
    let bind = |text, scale| {
        grammar::ClauseParser::new()
            .parse_str(text)
            .unwrap()
            .bind(dec(scale))
    };
    assert_eq!(
        bind("price = 1.0000001", 6),
        Err(Unscalable {
            value: Value::Decimal(Decimal::parse("1.0000001").unwrap()),
            error: ScaleError::TooPrecise,
        })
    );
    assert_eq!(
        bind("price IN {1.5, 2.125}", 2).map_err(|e| e.value.to_string()),
        Err("2.125".to_string())
    );
    assert!(bind("price = 2.1250", 3).is_ok());
}

/// More than 18 digits, or than 18 places, is a parse error.
#[test]
fn a_decimal_with_too_many_digits_is_out_of_range() {
    for text in [
        "price = 1234567890123456789.0",
        "price < 0.0000000000000000001",
    ] {
        assert!(
            matches!(
                grammar::ClauseParser::new().parse_str(text),
                Err(ParseError::User {
                    error: ExprError::Decimal(DecimalError::OutOfRange(_))
                })
            ),
            "{text}"
        );
    }
}

/// Neither `1.` nor `.5` is a number, nor is `1e3`.
#[test]
fn malformed_decimals_dont_parse() {
    for text in ["price = 1.", "price = .5", "price = 1e3"] {
        assert!(
            grammar::ClauseParser::new().parse_str(text).is_err(),
            "{text}"
        );
    }
}

/// Nothing is above `MAX` or below `MIN`, so these are `age ∈ {}`.
#[test]
fn parse_comparison_past_the_ends_is_an_empty_set() {
    for text in ["age > 9223372036854775807", "age < -9223372036854775808"] {
        assert_eq!(
            grammar::ClauseParser::new().parse_str(text),
            Ok(Term::is_in("age", vec![])),
            "{text}"
        );
    }
}

#[test]
fn parse_greater_than_or_equal_clause() {
    let dnf = DisjunctiveNormalForm::try_from(
        grammar::ExprParser::new().parse_str("age >= 3").unwrap(),
    )
    .unwrap();
    assert_eq!(
        dnf.iter().next().unwrap().terms(),
        [range("age", 3, i64::MAX)]
    );
}

/// Two terms, not one intersected range: a multi-valued `age = {10, 40}`
/// satisfies it.
#[test]
fn parse_range_expression() {
    let dnf = DisjunctiveNormalForm::try_from(
        grammar::ExprParser::new()
            .parse_str("age > 20 AND age < 30")
            .unwrap(),
    )
    .unwrap();
    let terms: Vec<_> = dnf
        .iter()
        .next()
        .unwrap()
        .terms()
        .iter()
        .cloned()
        .map(on_integers)
        .collect();
    assert_eq!(
        terms,
        [range("age", i64::MIN, 29), range("age", 21, i64::MAX)]
    );
}

#[test]
fn parse_not_comparison_is_an_exclusion() {
    let dnf = DisjunctiveNormalForm::try_from(
        grammar::ExprParser::new()
            .parse_str("NOT age > 20")
            .unwrap(),
    )
    .unwrap();
    let mut excluded = range("age", 21, i64::MAX);
    excluded.negated = true;
    let terms: Vec<_> = dnf
        .iter()
        .next()
        .unwrap()
        .terms()
        .iter()
        .cloned()
        .map(on_integers)
        .collect();
    assert_eq!(terms, [excluded]);
}

#[test]
fn parse_ordered_string_is_an_error() {
    for text in ["name > 'm'", "'m' <= name"] {
        assert_eq!(
            grammar::ClauseParser::new().parse_str(text),
            Err(ParseError::User {
                error: ExprError::CannotOrderString(text.to_string())
            })
        );
    }
}

#[test]
fn parse_comparison_without_one_field_is_an_error() {
    let parser = grammar::ClauseParser::new();
    assert_eq!(
        parser.parse_str("age < height"),
        Err(ParseError::User {
            error: ExprError::TwoFields("age < height".to_string())
        })
    );
    assert_eq!(
        parser.parse_str("3 < 4"),
        Err(ParseError::User {
            error: ExprError::NoField("3 < 4".to_string())
        })
    );
}

// ---- Booleans ---------------------------------------------------------

#[test]
fn parse_boolean_values() {
    let parser = grammar::ClauseParser::new();
    assert_eq!(
        parser.parse_str("done = TRUE"),
        Ok(Term::is_in("done", vec![Value::Boolean(true)]))
    );
    assert_eq!(
        parser.parse_str("FALSE != done"),
        Ok(Term::not_in("done", vec![Value::Boolean(false)]))
    );
    assert_eq!(
        parser.parse_str("done IN {TRUE, FALSE}"),
        Ok(Term::is_in(
            "done",
            vec![Value::Boolean(true), Value::Boolean(false)]
        ))
    );
}

/// A field alone is `field = TRUE`, wherever a clause may stand.
#[test]
fn parse_bare_field_as_true() {
    let expr = |s| grammar::ExprParser::new().parse_str(s).unwrap();
    assert_eq!(
        grammar::ClauseParser::new().parse_str("done"),
        Ok(Term::is_in("done", vec![Value::Boolean(true)]))
    );
    assert_eq!(
        expr("done AND NOT late OR (a = 1 AND b)"),
        expr("done = TRUE AND NOT late = TRUE OR (a = 1 AND b = TRUE)")
    );
}

/// `NOT late` excludes `late = TRUE`; it isn't `late = FALSE`, which an
/// assignment must state. With several values per field, the two differ.
#[test]
fn normalize_negated_bare_field_to_an_exclusion() {
    let expr = grammar::ExprParser::new().parse_str("done AND NOT late");
    let dnf = DisjunctiveNormalForm::try_from(expr.unwrap()).unwrap();
    let disjuncts: Vec<String> = dnf.iter().map(|c| c.to_string()).collect();
    assert_eq!(disjuncts, ["done ∈ {TRUE} ∧ late ∉ {TRUE}"]);
}

/// `TRUE` and `FALSE` are reserved: neither names a field.
#[test]
fn parse_boolean_keywords_are_not_fields() {
    let parser = grammar::ExprParser::new();
    for text in ["TRUE = 1", "TRUE", "a AND FALSE", "TRUE IN {1}"] {
        assert!(parser.parse_str(text).is_err(), "{text}");
    }
    for text in ["True = 1", "a and false", "true IN {1}"] {
        assert!(parser.parse_str(text).is_err(), "{text}");
    }
    assert_eq!(
        parser.parse_str("done and not late = false"),
        parser.parse_str("done AND NOT late = FALSE"),
    );
}

#[test]
fn parse_ordered_boolean_is_an_error() {
    for text in ["done > FALSE", "TRUE <= done"] {
        assert_eq!(
            grammar::ClauseParser::new().parse_str(text),
            Err(ParseError::User {
                error: ExprError::CannotOrderBoolean(text.to_string())
            })
        );
    }
}

// ---- BETWEEN ----------------------------------------------------------

#[test]
fn parse_between_as_one_range() {
    assert_eq!(
        grammar::ClauseParser::new().parse_str("age BETWEEN 3 AND 7"),
        Ok(range("age", 3, 7))
    );
}

#[test]
fn parse_not_between_as_an_exclusion() {
    let mut excluded = range("age", 3, 7);
    excluded.negated = true;
    assert_eq!(
        grammar::ClauseParser::new().parse_str("age NOT BETWEEN 3 AND 7"),
        Ok(excluded.clone())
    );
    for text in ["age NOT BETWEEN 3 AND 7", "NOT (age BETWEEN 3 AND 7)"] {
        let dnf = DisjunctiveNormalForm::try_from(
            grammar::ExprParser::new().parse_str(text).unwrap(),
        )
        .unwrap();
        assert_eq!(
            dnf.iter().next().unwrap().terms(),
            [excluded.clone()],
            "{text}"
        );
    }
}

/// Nothing is from 7 to 3, as in SQL.
#[test]
fn parse_reversed_between_is_an_empty_set() {
    assert_eq!(
        grammar::ClauseParser::new().parse_str("age BETWEEN 7 AND 3"),
        Ok(Term::is_in("age", vec![]))
    );
}

#[test]
fn parse_between_negative_bounds() {
    let parser = grammar::ClauseParser::new();
    assert_eq!(
        parser.parse_str("t BETWEEN -10 AND -3"),
        Ok(range("t", -10, -3))
    );
    assert_eq!(
        parser.parse_str("t BETWEEN - 3 AND 4"),
        Ok(range("t", -3, 4))
    );
}

/// The second `AND` is the conjunction's.
#[test]
fn parse_between_in_a_conjunction() {
    let dnf = DisjunctiveNormalForm::try_from(
        grammar::ExprParser::new()
            .parse_str("age BETWEEN 3 AND 7 AND city = 'NYC'")
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        dnf.iter().next().unwrap().terms(),
        [
            range("age", 3, 7),
            Term::is_in("city", vec![Value::String("NYC".to_string())]),
        ]
    );
}

#[test]
fn parse_between_unordered_bound_is_an_error() {
    let parser = grammar::ClauseParser::new();
    for text in ["name BETWEEN 'a' AND 'm'", "age NOT BETWEEN 3 AND 'x'"] {
        assert_eq!(
            parser.parse_str(text),
            Err(ParseError::User {
                error: ExprError::CannotOrderString(text.to_string())
            }),
            "{text}"
        );
    }
    let text = "done BETWEEN FALSE AND TRUE";
    assert_eq!(
        parser.parse_str(text),
        Err(ParseError::User {
            error: ExprError::CannotOrderBoolean(text.to_string())
        })
    );
}

/// Keywords are case-insensitive: lowercase and mixed-case expressions
/// parse as their uppercase spelling does.
#[test]
fn parse_keywords_in_any_case() {
    let parser = grammar::ExprParser::new();
    for (text, upper) in [
        ("age between 3 and 7", "age BETWEEN 3 AND 7"),
        ("age Not Between 3 And 7", "age NOT BETWEEN 3 AND 7"),
        (
            "city in {'NYC'} or not (zone not in {1, 2})",
            "city IN {'NYC'} OR NOT (zone NOT IN {1, 2})",
        ),
        ("done = true or late = False", "done = TRUE OR late = FALSE"),
    ] {
        assert_eq!(parser.parse_str(text), parser.parse_str(upper), "{text}");
        assert!(parser.parse_str(text).is_ok(), "{text}");
    }
}

/// An OpenRTB-style targeting expression: dotted field names, strings in
/// either quote, and an `OR` of `AND`s under the conjunction, which
/// normalizes to one conjunction per segment pair.
#[test]
fn parse_dotted_names_from_a_bid_request() {
    let source = r#"(
      imp.banner.w=300 AND imp.banner.h=250 AND imp.banner.pos=1
    ) AND (
      device.geo.country='USA' AND device.geo.region IN {'VA', "MD", "DC"}
    ) AND (
      device.os='iOS' AND device.devicetype=4
    ) AND (
      site.cat IN {'IAB19', 'IAB13'}
      AND site.domain IN {'blockedsite.example.com'}
    ) AND (
      (
        (
            user.data.segment.id='seg_90210' OR
            user.data.segment.id='seg_90211'
        ) AND user.data.segment.id='seg_80211'
      ) OR (
        (
            user.data.segment.id='seg_90212' OR
            user.data.segment.id='seg_90213'
        ) AND user.data.segment.id='seg_80211'
      )
    )"#;
    let expr = grammar::ExprParser::new().parse_str(source).unwrap();
    let region = Term::is_in(
        "device.geo.region",
        vec![
            Value::String("VA".into()),
            Value::String("MD".into()),
            Value::String("DC".into()),
        ],
    );
    assert!(expr.terms().any(|t| *t == region));

    let dnf = DisjunctiveNormalForm::try_from(expr).unwrap();
    assert_eq!(dnf.len(), 4);
    for conjunction in dnf.iter() {
        let segment = Term::is_in(
            "user.data.segment.id",
            vec![Value::String("seg_80211".into())],
        );
        assert_eq!(conjunction.terms().len(), 11, "{conjunction:?}");
        assert!(conjunction.terms().contains(&segment), "{conjunction:?}");
    }
}
