/*
  ██████╗ ██╗   ██╗███╗   ███╗██████╗
  ██╔══██╗██║   ██║████╗ ████║██╔══██╗
  ██████╔╝██║   ██║██╔████╔██║██████╔╝
  ██╔══██╗██║   ██║██║╚██╔╝██║██╔═══╝
  ██║  ██║╚██████╔╝██║ ╚═╝ ██║██║
  ╚═╝  ╚═╝ ╚═════╝ ╚═╝     ╚═╝╚═╝
*/

mod assignment;
mod commands;
mod document;
mod expr;
mod index;
mod term;

use commands::ast::Command;
use expr::normalize::DisjunctiveNormalForm;
use index::ConjunctionIndex;

/// Uses `OR` under `AND`, a negated group (De Morgan), `IN`, `NOT IN` and
/// `!=`. Every conjunction it expands to keeps at least one positive term:
/// all-negative conjunctions never match yet (#1).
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

fn main() {
    // Parse: text -> BooleanExpr.
    let parsed = expr::grammar::ExprParser::new()
        .parse(EXPRESSION)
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
            parser.parse(text).expect("command parses")
        else {
            unreachable!("only MATCH commands here");
        };
        let hits: Vec<_> = index.match_iter(&assignment).collect();
        let matched = !hits.is_empty();
        let status = if matched == expected {
            "ok"
        } else {
            "UNEXPECTED"
        };
        println!(
            "{text:<48} -> {} via {hits:?} [{status}]",
            if matched { "match   " } else { "no match" },
        );
    }
}
