//! Command parser tests. The expression inside an `INSERT` is parsed with
//! the expression grammar, which has its own tests.

use lalrpop_util::ParseError;

use crate::core::assignment::KeyValue;
use crate::core::commands::Command;
use crate::core::commands::error::CommandError;
use crate::core::commands::grammar;
use crate::core::document::{Document, DuplicateAttribute};
use crate::core::expr::grammar::ExprParser;
use crate::core::value::{Value, ValueRef};

fn kv<'a>(
    key: &'a str,
    value: impl Into<ValueRef<'a>>,
) -> KeyValue<'a, &'a str> {
    KeyValue::new(key, value)
}

#[test]
fn parse_insert_command() {
    let c = grammar::CommandParser::new()
        .parse_str("INSERT city IN {'NYC', 'ATL'} AND age=25 MATCHING {id=8}");
    assert_eq!(
        c.unwrap(),
        Command::Insert {
            expr: ExprParser::new()
                .parse_str("city IN {'NYC', 'ATL'} AND age=25")
                .unwrap(),
            document: Document::new(vec![("id".to_string(), 8.into())])
                .unwrap(),
        }
    );
}

#[test]
fn parse_insert_expression_may_contain_matching_in_a_string() {
    let source = "NOT (a = 'MATCHING'  OR  b IN {1,2})";
    let text = format!("INSERT {source} MATCHING {{id=1}}");
    let c = grammar::CommandParser::new().parse_str(&text);
    let Command::Insert { expr, .. } = c.unwrap() else {
        panic!("not an insert");
    };
    assert_eq!(expr, ExprParser::new().parse_str(source).unwrap());
}

#[test]
fn parse_insert_rejects_an_invalid_expression() {
    // `age` and `=` in a row: two comparisons with no `AND` between them.
    let text = "INSERT city='NYC' age=3 MATCHING {id=3}";
    let e = grammar::CommandParser::new().parse_str(text).unwrap_err();
    // Positions are in the command, not the expression.
    let ParseError::UnrecognizedToken {
        token: (start, _, _),
        ..
    } = e
    else {
        panic!("expected an unrecognized token, got {e:?}");
    };
    assert_eq!(&text[start..start + 3], "age");
}

/// Command keywords are case-insensitive too, inside and outside the
/// expression.
#[test]
fn parse_commands_in_any_case() {
    let parser = grammar::CommandParser::new();
    for (text, upper) in [
        (
            "insert city='NYC' and age>=3 matching {id=3}",
            "INSERT city='NYC' AND age>=3 MATCHING {id=3}",
        ),
        ("Match {done=true}", "MATCH {done=TRUE}"),
        ("describe people", "DESCRIBE people"),
    ] {
        assert_eq!(parser.parse_str(text), parser.parse_str(upper), "{text}");
        assert!(parser.parse_str(text).is_ok(), "{text}");
    }
}

#[test]
fn parse_insert_requires_an_expression() {
    assert!(
        grammar::CommandParser::new()
            .parse_str("INSERT MATCHING {id=3}")
            .is_err()
    );
}

#[test]
fn parse_insert_document_with_several_attributes() {
    let c = grammar::CommandParser::new()
        .parse_str("INSERT age=3 MATCHING {id=3, name='kid'};");
    let Command::Insert { document, .. } = c.unwrap() else {
        panic!("not an insert");
    };
    assert_eq!(document.get("id"), Some(&Value::Integer(3)));
    assert_eq!(document.get("name"), Some(&"kid".into()));
}

#[test]
fn parse_insert_rejects_duplicate_document_attribute() {
    let c = grammar::CommandParser::new()
        .parse_str("INSERT age=3 MATCHING {id=3, id=4}");
    assert_eq!(
        c.unwrap_err(),
        ParseError::User {
            error: CommandError::DuplicateAttribute(DuplicateAttribute(
                "id".to_string()
            ))
        }
    );
}

#[test]
fn parse_match_command_with_space_separated_attributes() {
    let c =
        grammar::CommandParser::new().parse_str("MATCH {city='NYC' age=25};");
    assert_eq!(
        c.unwrap(),
        Command::Match {
            assignment: vec![kv("city", "NYC"), kv("age", 25)],
        }
    );
}

#[test]
fn parse_match_allows_repeated_keys() {
    // A repeated field has several values.
    let c = grammar::CommandParser::new().parse_str("MATCH {tag='a' tag='b'}");
    assert_eq!(
        c.unwrap(),
        Command::Match {
            assignment: vec![kv("tag", "a"), kv("tag", "b")],
        }
    );
}

#[test]
fn parse_match_negative_integers() {
    let c = grammar::CommandParser::new()
        .parse_str("MATCH {age=-3 low=-9223372036854775808}");
    assert_eq!(
        c.unwrap(),
        Command::Match {
            assignment: vec![kv("age", -3), kv("low", i64::MIN)],
        }
    );
}

#[test]
fn parse_match_integer_overflow_is_an_error() {
    let c = grammar::CommandParser::new()
        .parse_str("MATCH {age=99999999999999999999}");
    assert_eq!(
        c.unwrap_err(),
        ParseError::User {
            error: CommandError::IntegerOverflow(
                "99999999999999999999".to_string()
            )
        }
    );
}

#[test]
fn parse_describe_the_session_space() {
    let parser = grammar::CommandParser::new();
    for text in ["DESCRIBE", "DESCRIBE;"] {
        assert_eq!(
            parser.parse_str(text),
            Ok(Command::Describe { space: None })
        );
    }
}

#[test]
fn parse_describe_a_named_space() {
    assert_eq!(
        grammar::CommandParser::new().parse_str("DESCRIBE targeting;"),
        Ok(Command::Describe {
            space: Some("targeting")
        })
    );
}

/// `DESCRIBE` is reserved, so it can't name a space or a field.
#[test]
fn parse_describe_is_a_keyword() {
    let parser = grammar::CommandParser::new();
    assert!(parser.parse_str("DESCRIBE DESCRIBE").is_err());
    assert!(parser.parse_str("MATCH {DESCRIBE=1}").is_err());
}

/// `Command::keyword`, completion and the parser all spell keywords from
/// the lexer's `COMMAND_KEYWORDS`: each command's text starts with its
/// `keyword()`, and each keyword lexes back to its token, which prints as
/// the keyword in parse errors.
#[test]
fn keywords_agree_with_the_parser() {
    use crate::core::lexer::{COMMAND_KEYWORDS, Lexer};

    let parser = grammar::CommandParser::new();
    for text in ["INSERT a = 1 MATCHING {}", "MATCH {a=1}", "DESCRIBE"] {
        let command = parser.parse_str(text).unwrap();
        assert!(text.starts_with(command.keyword()), "{text}");
    }
    for &(word, tok) in COMMAND_KEYWORDS {
        let lexed: Vec<_> = Lexer::new(word, COMMAND_KEYWORDS)
            .map(|t| t.unwrap().1)
            .collect();
        assert_eq!(lexed, [tok]);
        assert_eq!(tok.to_string(), word);
    }
}

#[test]
fn parse_booleans_in_documents_and_assignments() {
    let parser = grammar::CommandParser::new();
    let c =
        parser.parse_str("INSERT done AND NOT late MATCHING {id=1, ok=TRUE}");
    assert_eq!(
        c.unwrap(),
        Command::Insert {
            expr: ExprParser::new().parse_str("done AND NOT late").unwrap(),
            document: Document::new(vec![
                ("id".to_string(), 1.into()),
                ("ok".to_string(), Value::Boolean(true)),
            ])
            .unwrap(),
        }
    );
    assert_eq!(
        parser.parse_str("MATCH {done=TRUE, late=FALSE}").unwrap(),
        Command::Match {
            assignment: vec![kv("done", true), kv("late", false)],
        }
    );
    assert!(parser.parse_str("MATCH {TRUE=1}").is_err());
}

/// Dotted names work in all three places a name goes: an `INSERT`'s
/// expression and document, and a `MATCH`'s assignment.
#[test]
fn parse_dotted_names() {
    let parser = grammar::CommandParser::new();
    assert_eq!(
        parser
            .parse_str(
                r#"INSERT device.geo.country = "USA" MATCHING {deal.id=7}"#
            )
            .unwrap(),
        Command::Insert {
            expr: ExprParser::new()
                .parse_str("device.geo.country = 'USA'")
                .unwrap(),
            document: Document::new(vec![("deal.id".to_string(), 7.into())])
                .unwrap(),
        }
    );
    assert_eq!(
        parser
            .parse_str(r#"MATCH {device.geo.country="USA" imp.banner.w=300}"#)
            .unwrap(),
        Command::Match {
            assignment: vec![
                kv("device.geo.country", "USA"),
                kv("imp.banner.w", 300),
            ],
        }
    );
}
