# Command Grammar

This is the reference for the command language defined in
[`src/core/commands/grammar.lalrpop`](../src/core/commands/grammar.lalrpop).
The grammar is compiled by [LALRPOP](https://github.com/lalrpop/lalrpop) into
`grammar::CommandParser` (plus `grammar::ExprSourceParser`, used mainly in
tests).

```rust,ignore
let command = grammar::CommandParser::new()
    .parse("MATCH {city='NYC' age=25} | {&id, $age};")?;
```

This grammar is meant for the client. It parses a whole command but only
*lexes* the boolean expression in an `INSERT`, passing it on as its exact
source text. The server parses that text with the
[boolean expression grammar][boolean_expr].

## Overview

There are two commands. `INSERT` stores a **document** under a boolean
expression. `MATCH` takes an **assignment** and returns every stored document
whose expression it satisfies, optionally narrowed by a **projection**.

```text
INSERT city IN {'NYC', 'ATL'} AND age = 25 MATCHING {id=8}
MATCH {city='NYC' age=25} | {&id, $age};
```

A command may end with `;`. Each parse reads exactly one command.

## EBNF

ISO/W3C-style EBNF. Terminals are quoted; regular expressions give the lexical
form of `field`, `int`, and `str`. LALRPOP's default lexer skips whitespace
between tokens.

```ebnf
command     ::= ( insert | match ) [ ";" ] ;

insert      ::= "INSERT" expr_source "MATCHING" document ;

match       ::= "MATCH" assignment [ "|" projection ] ;

expr_source ::= expr_token { expr_token } ;

expr_token  ::= field | int | str
              | "AND" | "OR" | "NOT" | "IN"
              | "(" | ")" | "{" | "}" | ","
              | "=" | "!=" | "<" | "<=" | ">" | ">=" | "-" ;

document    ::= "{" fields "}" ;

assignment  ::= "{" fields "}" ;

fields      ::= { field_value [ "," ] } ;

field_value ::= field "=" value ;

projection  ::= "{" [ item { "," item } [ "," ] ] "}" ;

item        ::= "&" field
              | "$" field ;

value       ::= int | str ;

field       ::= /[a-zA-Z_][a-zA-Z0-9_]*/ ;
int         ::= /[0-9]+/ ;
str         ::= /'[^']*'/ ;
```

## Railroad diagrams

These are Mermaid flowcharts drawn as railroad diagrams. Read each one left to
right from the start dot to the end dot, along any path. Rounded (stadium)
nodes are literal tokens, rectangles are other rules, and slanted nodes are
character classes. A path that loops back means the item can repeat.

### command

```mermaid
flowchart LR
    s(( )) --> i[insert]
    s --> m[match]
    i --> e(( ))
    m --> e
    i --> semi([";"]) --> e
    m --> semi
```

### insert

```mermaid
flowchart LR
    s(( )) --> kw(["INSERT"]) --> x[expr_source] --> ms(["MATCHING"]) --> d[document] --> e(( ))
```

### match

```mermaid
flowchart LR
    s(( )) --> kw(["MATCH"]) --> a[assignment] --> e(( ))
    a --> bar(["|"]) --> p[projection] --> e
```

### expr_source

One or more expression tokens, up to `MATCHING`. The tokens are not checked
against the expression grammar; their source text is kept as written.

```mermaid
flowchart LR
    s(( )) --> t[expr_token] --> e(( ))
    t --> t
```

### expr_token

```mermaid
flowchart LR
    s(( )) --> f[field] --> e(( ))
    s --> i[int] --> e
    s --> st[str] --> e
    s --> kw(["AND · OR · NOT · IN"]) --> e
    s --> br(["( · ) · { · } · ,"]) --> e
    s --> op(["= · != · < · <= · > · >= · -"]) --> e
```

### document

```mermaid
flowchart LR
    s(( )) --> o(["{"]) --> f[fields] --> c(["}"]) --> e(( ))
```

### assignment

Same shape as `document`; only the meaning of a repeated key differs (see
[Semantics](#semantics)).

```mermaid
flowchart LR
    s(( )) --> o(["{"]) --> f[fields] --> c(["}"]) --> e(( ))
```

### fields

Zero or more `field_value`s, each optionally followed by a comma. Both
`{id=3, age=4}` and `{city='NYC' age=25}` are accepted, as is a trailing comma.

```mermaid
flowchart LR
    s(( )) --> e(( ))
    s --> fv[field_value]
    fv --> e
    fv --> comma([","])
    comma --> e
    comma --> fv
    fv --> fv
```

### field_value

```mermaid
flowchart LR
    s(( )) --> f[field] --> eq(["="]) --> v[value] --> e(( ))
```

### projection

Empty projections (`{}`) and a trailing comma (`{&id, $age,}`) are both
accepted.

```mermaid
flowchart LR
    s(( )) --> o(["{"])
    o --> c(["}"]) --> e(( ))
    o --> i[item]
    i --> c
    i --> comma([","])
    comma --> i
    comma --> c
```

### item

```mermaid
flowchart LR
    s(( )) --> amp(["&"]) --> f[field] --> e(( ))
    s --> dol(["$"]) --> f
```

### value

```mermaid
flowchart LR
    s(( )) --> i[int] --> e(( ))
    s --> st[str] --> e
```

### Lexical rules

These mirror the boolean expression grammar's. They are repeated in the
command grammar rather than shared, so the client and server grammars stay
independent.

`field`:

```mermaid
flowchart LR
    s(( )) --> h[/"a-z A-Z _"/] --> e(( ))
    h --> t[/"a-z A-Z 0-9 _"/] --> e
    t --> t
```

`int`:

```mermaid
flowchart LR
    s(( )) --> d[/"0-9"/] --> e(( ))
    d --> d
```

`str`:

```mermaid
flowchart LR
    s(( )) --> o(["'"]) --> c(["'"]) --> e(( ))
    o --> ch[/"any char except '"/] --> c
    ch --> ch
```

## Semantics

The parser produces a `Command`:

| Syntax                         | Result                                                          |
|--------------------------------|-----------------------------------------------------------------|
| `INSERT x MATCHING {k=v, …}`   | `Command::Insert { expr: "x", document }`                       |
| `MATCH {k=v …}`                | `Command::Match { assignment, projection: None }`               |
| `MATCH {k=v …} \| {i, …}`      | `Command::Match { assignment, projection: Some(vec![i, …]) }`   |

The parts map as follows:

| Syntax        | Result                                                            |
|---------------|-------------------------------------------------------------------|
| `expr_source` | its exact source text, from the first token to the last           |
| `document`    | `Document`, fields in the order written                           |
| `assignment`  | `Vec<KeyValue>`, fields in the order written                      |
| `&f`          | `Projection::Document("f")`: taken from the matched document      |
| `$f`          | `Projection::Assignment("f")`: echoed from the `MATCH` assignment |
| `int`         | `Value::Integer`                                                  |
| `str`         | `Value::String`, without the quotes                               |

A repeated key means different things in the two field lists:

| Where        | `{tag='a' tag='b'}`                                        |
|--------------|------------------------------------------------------------|
| `document`   | error: `CommandError::DuplicateField("tag")`               |
| `assignment` | a multi-valued attribute: `tag` has both `'a'` and `'b'`   |

## Lexical notes and limitations

- **Keywords are uppercase and reserved.** `INSERT`, `MATCH`, `MATCHING`,
  `AND`, `OR`, `NOT`, and `IN` are all tokens of this grammar, so none of them
  can be a field name in a document, assignment, or projection. `INSERT`,
  `MATCH`, and `MATCHING` also can't appear inside an `INSERT` expression.
- **The expression is lexed, not parsed.** Any run of `expr_token`s is
  accepted, so `INSERT city='NYC' and age>=3 MATCHING {id=3}` gets through the
  client and is rejected by the server (lowercase `and`, and ordering
  comparisons are tracked in #4). Because it is lexed, a string such as
  `'MATCHING'` inside the expression does not end it.
- **Errors inside the expression** come from the server's parser, so their
  positions are relative to the expression text, not the command.
- **Values** are only integers and strings. Sets such as `{1, 2}` can't be a
  document or assignment value; repeat the key in an assignment instead.
- **Integers** are non-negative decimal `i64` values. A literal that overflows
  `i64` is a parse error (`CommandError::IntegerOverflow`). `-` is only a
  token inside an expression.
- **Strings** are single-quoted, with no escape sequences. A string can't
  contain `'`.
- **Not yet supported:** `DESCRIBE`, and more than one command per parse.

[boolean_expr]: boolean_expr.md
