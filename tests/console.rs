//! Drives the server console as a user would, with the README's commands.

use rump::server::console;
use std::sync::RwLock;

use rump::server::engine::DnfEngine;
use rump::server::session::{DEFAULT_SPACE, Session};
use rump::server::space::Space;

fn session(input: &str) -> String {
    let engine = RwLock::new(DnfEngine::new());
    let space = Space::new(DEFAULT_SPACE, &engine);
    let mut output = Vec::new();
    console::run(&Session::new(&space), input.as_bytes(), &mut output)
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
        "default> <<inserted 1 conjunction(s)\n\
         default> <<inserted 2 conjunction(s)\n\
         default> <<inserted 1 conjunction(s)\n\
         default> <<[\n    {id=3}\n    {id=8}\n]\n\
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
        "default> <<inserted 1 conjunction(s)\n\
         default> error: attribute age is integer, not string\n\
         default> <<[\n    {id=1}\n]\n\
         default> \n"
    );
}
