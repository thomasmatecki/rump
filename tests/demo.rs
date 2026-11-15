//! End to end through the core: parse an expression, normalize it to DNF,
//! index it, and match assignments parsed from `MATCH` commands.

use rump::core::assignment::KeyValue;
use rump::core::commands::{self, ast::Command};
use rump::core::expr::{self, normalize::DisjunctiveNormalForm};
use rump::core::index::ConjunctionIndex;

/// Uses `OR` under `AND`, a negated group (De Morgan), `IN`, `NOT IN` and
/// `!=`.
const EXPRESSION: &str = "(city IN {'NYC', 'ATL'} OR state = 'CA') \
     AND NOT (age = 3 OR tier != 'gold') \
     AND device NOT IN {'tv'}";

/// Assignments to try, with whether each should match.
const MATCHES: [(&str, bool); 6] = [
    ("MATCH {city='NYC' tier='gold' age=30}", true),
    ("MATCH {state='CA' tier='gold' device='phone'}", true),
    ("MATCH {city='ATL' state='CA' tier='gold'}", true),
    ("MATCH {city='NYC' tier='gold' age=3}", false),
    ("MATCH {city='NYC' tier='silver'}", false),
    ("MATCH {city='ATL' tier='gold' device='tv'}", false),
];

#[test]
fn expression_matches_expected_assignments() {
    // Parse: text -> BooleanExpr.
    let parsed = expr::grammar::ExprParser::new()
        .parse_str(EXPRESSION)
        .expect("expression parses");
    println!("expression:\n  {EXPRESSION}\n");

    // Normalize: BooleanExpr -> DNF, an OR of conjunctions.
    let dnf =
        DisjunctiveNormalForm::try_from(parsed).expect("expression normalizes");
    println!("DNF ({} conjunctions):", dnf.len());
    for conjunction in dnf.iter() {
        println!("  {conjunction}   (size {})", conjunction.size());
    }

    // Index: each conjunction gets its own id. One INSERT expands to several,
    // so a match on any of them is a match on the expression.
    let mut index = ConjunctionIndex::new();
    let ids: Vec<_> = dnf.into_iter().map(|c| index.insert(c)).collect();
    println!("\ninserted as conjunction ids {ids:?}\n");

    // Match: parse each MATCH command and look its assignment up.
    let parser = commands::grammar::CommandParser::new();
    for (text, expected) in MATCHES {
        let Command::Match { assignment, .. } =
            parser.parse_str(text).expect("command parses")
        else {
            unreachable!("only MATCH commands here");
        };
        // The index is keyed by `String` here; a server's is keyed by
        // `FieldId`, which a space looks up for each name.
        let assignment: Vec<_> = assignment
            .iter()
            .map(|kv| KeyValue::new(kv.key.to_string(), kv.value))
            .collect();
        let hits: Vec<_> = index.match_iter(&assignment).collect();
        let matched = !hits.is_empty();
        println!(
            "{text:<48} -> {} via {hits:?}",
            if matched { "match   " } else { "no match" },
        );
        assert_eq!(matched, expected, "{text}");
    }
}
