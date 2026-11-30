//! Drives the server console as a user would, with the README's commands.

use rump::server::console;

use rump::server::registry::Registry;
use rump::server::session::Session;

fn session(input: &str) -> String {
    let registry = Registry::default();
    let session = Session::new(&registry);
    let mut output = Vec::new();
    console::run(&session, input.as_bytes(), &mut output)
        .expect("console runs");
    String::from_utf8(output).expect("output is UTF-8")
}

#[test]
fn insert_then_match() {
    let output = session(
        "INSERT city='NYC' AND age=25 MATCHING {id=3}\n\
         INSERT city IN {'NYC', 'ATL'} AND (age=25 OR age=26) MATCHING {id=8}\n\
         INSERT city='ATL' MATCHING {id=9}\n\
         MATCH {city='NYC' age=25};\n",
    );
    assert_eq!(
        output,
        "default> <<inserted\n\
         default> <<inserted\n\
         default> <<inserted\n\
         default> <<[\n    {id=3}\n    {id=8}\n]\n\
         default> \n"
    );
}

/// Keywords may be written in any case, as in SQL.
#[test]
fn lowercase_keywords() {
    let output = session(
        "insert city='NYC' and age between 20 and 30 matching {id=3}\n\
         Insert done = true matching {id=4}\n\
         match {city='NYC' age=25};\n\
         match {done=True};\n",
    );
    assert_eq!(
        output,
        "default> <<inserted\n\
         default> <<inserted\n\
         default> <<[\n    {id=3}\n]\n\
         default> <<[\n    {id=4}\n]\n\
         default> \n"
    );
}

/// `-3` in an expression, an assignment and a document is the same integer.
#[test]
fn negative_integers_match() {
    let output = session(
        "INSERT temp=-3 MATCHING {id=-1}\n\
         INSERT temp IN {-4, 5} MATCHING {id=2}\n\
         MATCH {temp=-3};\n",
    );
    assert_eq!(
        output,
        "default> <<inserted\n\
         default> <<inserted\n\
         default> <<[\n    {id=-1}\n]\n\
         default> \n"
    );
}

/// Each comparison needs some value of `age`, not the same one, so
/// `{age=10 age=40}` satisfies `age>20 AND age<30`. `NOT age>20` holds
/// without an `age`.
#[test]
fn ordering_comparisons_match() {
    let output = session(
        "INSERT age>=21 MATCHING {id=1}\n\
         INSERT age>20 AND age<30 MATCHING {id=2}\n\
         INSERT NOT age>20 MATCHING {id=3}\n\
         MATCH {age=25};\n\
         MATCH {age=40};\n\
         MATCH {age=10 age=40};\n\
         MATCH {city='NYC'};\n",
    );
    assert_eq!(
        output,
        "default> <<inserted\n\
         default> <<inserted\n\
         default> <<inserted\n\
         default> <<[\n    {id=1}\n    {id=2}\n]\n\
         default> <<[\n    {id=1}\n]\n\
         default> <<[\n    {id=1}\n    {id=2}\n]\n\
         default> <<[\n    {id=3}\n]\n\
         default> \n"
    );
}

/// `BETWEEN` needs one value of `age` in the range, so `{age=1 age=9}`
/// matches the two comparisons but not `age BETWEEN 3 AND 7`. `NOT BETWEEN`
/// holds without an `age`.
#[test]
fn between_matches_one_value_in_range() {
    let output = session(
        "INSERT age BETWEEN 3 AND 7 MATCHING {id=1}\n\
         INSERT age >= 3 AND age <= 7 MATCHING {id=2}\n\
         INSERT age NOT BETWEEN 3 AND 7 MATCHING {id=3}\n\
         MATCH {age=5};\n\
         MATCH {age=1 age=9};\n\
         MATCH {city='NYC'};\n",
    );
    assert_eq!(
        output,
        "default> <<inserted\n\
         default> <<inserted\n\
         default> <<inserted\n\
         default> <<[\n    {id=1}\n    {id=2}\n]\n\
         default> <<[\n    {id=2}\n    {id=3}\n]\n\
         default> <<[\n    {id=3}\n]\n\
         default> \n"
    );
}

#[test]
fn errors_do_not_end_the_session() {
    let output =
        session("MATCH nonsense\nINSERT city= MATCHING {id=1}\nMATCH {a=1}\n");
    // Parser errors span several lines, so check the prompts in order.
    let prompts: Vec<_> = output.split("default> ").skip(1).collect();
    assert!(prompts[0].starts_with("error: invalid command"), "{output}");
    assert!(prompts[1].starts_with("error: invalid command"), "{output}");
    assert_eq!(prompts[2], "<<[\n]\n", "{output}");
}

/// Blank lines and `#` comments print only the prompt, and the session goes
/// on past them.
#[test]
fn blank_lines_and_comments_are_skipped() {
    let output = session("\n# a comment\n   \nMATCH {a=1}\n");
    assert_eq!(
        output,
        "default> default> default> default> <<[\n]\ndefault> \n"
    );
}

/// The first `INSERT` types `age` as an integer in the space, so a later one
/// comparing it with a string is rejected and stores nothing.
#[test]
fn an_insert_conflicting_with_the_schema_is_rejected() {
    let output = session(
        "INSERT age=25 MATCHING {id=1}\n\
         INSERT age='25' OR city='NYC' MATCHING {id=2}\n\
         MATCH {age=25 city='NYC'}\n",
    );
    assert_eq!(
        output,
        "default> <<inserted\n\
         default> error: field age is integer, not string\n\
         default> <<[\n    {id=1}\n]\n\
         default> \n"
    );
}

/// `DESCRIBE` prints the session's space's schema; `DESCRIBE <space>` an open
/// space's, and fails for one that isn't open.
#[test]
fn describe_prints_a_spaces_schema() {
    let output = session(
        "DESCRIBE\n\
         INSERT city='NYC' AND age=25 MATCHING {id=3}\n\
         DESCRIBE;\n\
         DESCRIBE default\n\
         DESCRIBE targeting\n",
    );
    let schema = "<<{\n    fields={\n        age=(integer)\n        city=(string)\n    }\n}\n";
    assert_eq!(
        output,
        format!(
            "default> <<{{\n    fields={{\n    }}\n}}\n\
             default> <<inserted\n\
             default> {schema}\
             default> {schema}\
             default> error: no space named targeting\n\
             default> \n"
        )
    );
}

/// An expression nested far past the limit is rejected rather than
/// overflowing the stack, and the session goes on.
#[test]
fn a_deeply_nested_insert_is_rejected() {
    let levels = 100_000;
    let expr = format!(
        "{}a = 1{}",
        "a = 1 AND (".repeat(levels),
        ")".repeat(levels)
    );
    let output = session(&format!(
        "INSERT {expr} MATCHING {{id=1}}\n\
         INSERT a = 1 MATCHING {{id=2}}\n\
         MATCH {{a=1}}\n"
    ));
    assert_eq!(
        output,
        "default> error: invalid expression: expression nests more than 256 levels deep\n\
         default> <<inserted\n\
         default> <<[\n    {id=2}\n]\n\
         default> \n"
    );
}

/// A decimal field takes decimals and integers alike: `10` is `10.00`. Its
/// scale is the places of its first value, 2 for `0.50`, and a value with a
/// nonzero digit past it is an error. A strict integer bound keeps its
/// meaning on decimals, so `price > 9` matches `9.5`. Documents print their
/// decimals as written.
#[test]
fn decimals_match() {
    let output = session(
        "INSERT price = 0.50 MATCHING {id=0}\n\
         INSERT price > 9 MATCHING {id=1}\n\
         INSERT price BETWEEN 9.99 AND 10.01 MATCHING {id=2}\n\
         INSERT price IN {12.5, 10} MATCHING {id=3, price=12.50}\n\
         MATCH {price=9.5};\n\
         MATCH {price=10.00};\n\
         MATCH {price=10.02};\n\
         MATCH {price=10};\n\
         MATCH {price=12.5};\n\
         MATCH {price=12.505};\n\
         DESCRIBE;\n",
    );
    assert_eq!(
        output,
        "default> <<inserted\n\
         default> <<inserted\n\
         default> <<inserted\n\
         default> <<inserted\n\
         default> <<[\n    {id=1}\n]\n\
         default> <<[\n    {id=1}\n    {id=2}\n    {id=3, price=12.50}\n]\n\
         default> <<[\n    {id=1}\n]\n\
         default> <<[\n    {id=1}\n    {id=2}\n    {id=3, price=12.50}\n]\n\
         default> <<[\n    {id=1}\n    {id=3, price=12.50}\n]\n\
         default> error: 12.505 has more places than decimal field price's 2\n\
         default> <<{\n    fields={\n        price=(decimal(2))\n    }\n}\n\
         default> \n"
    );
}

/// A new field's scale is the most places written for it in the `INSERT`
/// that adds it, trailing zeros included, and may be past 6.
#[test]
fn a_decimal_fields_scale_comes_from_its_first_insert() {
    let output = session(
        "INSERT cost > 9.5 AND cost < 20.125 MATCHING {id=1}\n\
         INSERT rate = 1.50 MATCHING {id=2}\n\
         INSERT tiny = 0.000000001 MATCHING {id=3}\n\
         MATCH {tiny=0.000000001};\n\
         MATCH {cost=20.124 rate=1.5};\n\
         DESCRIBE;\n",
    );
    assert_eq!(
        output,
        "default> <<inserted\n\
         default> <<inserted\n\
         default> <<inserted\n\
         default> <<[\n    {id=3}\n]\n\
         default> <<[\n    {id=1}\n    {id=2}\n]\n\
         default> <<{\n    fields={\n        cost=(decimal(3))\n        \
         rate=(decimal(2))\n        tiny=(decimal(9))\n    }\n}\n\
         default> \n"
    );
}

/// A decimal on an integer field is a type mismatch, in an `INSERT` and in
/// a `MATCH`. On a decimal field, a value too large for its scale is an
/// error, and so is one with a nonzero digit past it, though a comparison
/// with such a bound just rounds.
#[test]
fn decimals_and_integers_dont_mix_the_other_way() {
    let output = session(
        "INSERT age = 3 MATCHING {id=1}\n\
         INSERT age = 3.5 MATCHING {id=2}\n\
         MATCH {age=3.5};\n\
         INSERT price = 1.0 MATCHING {id=3}\n\
         MATCH {price=1000000000000000000};\n\
         INSERT price = 1.05 MATCHING {id=4}\n\
         INSERT price < 1.05 MATCHING {id=5}\n\
         MATCH {price=1.0};\n",
    );
    assert_eq!(
        output,
        "default> <<inserted\n\
         default> error: field age is integer, not decimal\n\
         default> error: field age is integer, not decimal\n\
         default> <<inserted\n\
         default> error: 1000000000000000000 is too large for decimal field price\n\
         default> error: 1.05 has more places than decimal field price's 1\n\
         default> <<inserted\n\
         default> <<[\n    {id=3}\n    {id=5}\n]\n\
         default> \n"
    );
}
