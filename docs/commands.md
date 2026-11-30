# Command Grammar

This is the reference for the command language defined in
[`src/core/commands/grammar.lalrpop`](../src/core/commands/grammar.lalrpop).
The grammar is compiled by [LALRPOP](https://github.com/lalrpop/lalrpop) into
`grammar::CommandParser`.

```rust,ignore
let command = grammar::CommandParser::new()
    .parse("MATCH {city='NYC' age=25};")?;
```

It parses a whole command. The boolean expression in an `INSERT` is lexed
with this grammar's tokens, then parsed with the
[boolean expression grammar][boolean_expr].

## Overview

There are three commands. `INSERT` stores a **document** under a boolean
expression. `MATCH` takes an **assignment** and returns every stored document
whose expression it satisfies. `DESCRIBE` prints a space's **schema**: the
type of each field its expressions have used.

```text
INSERT city IN {'NYC', 'ATL'} AND age = 25 MATCHING {id=8}
MATCH {city='NYC' age=25};
DESCRIBE;
DESCRIBE targeting;
```

A command may end with `;`. Each parse reads exactly one command.

## EBNF

ISO/W3C-style EBNF. Terminals are quoted; regular expressions give the lexical
form of `name`, `int`, and `str`. LALRPOP's default lexer skips whitespace
between tokens.

```ebnf
command     ::= ( insert | match | describe ) [ ";" ] ;

insert      ::= "INSERT" expr_source "MATCHING" document ;

match       ::= "MATCH" assignment ;

describe    ::= "DESCRIBE" [ space ] ;

space       ::= name ;

expr_source ::= expr_token { expr_token } ;

expr_token  ::= name | int | decimal | str
              | "AND" | "OR" | "NOT" | "IN" | "BETWEEN" | "TRUE" | "FALSE"
              | "(" | ")" | "{" | "}" | ","
              | "=" | "!=" | "<" | "<=" | ">" | ">=" | "-" ;

document    ::= "{" attributes "}" ;

assignment  ::= "{" attributes "}" ;

attributes  ::= { attribute [ "," ] } ;

attribute   ::= name "=" value ;

value       ::= int | decimal | str | "TRUE" | "FALSE" ;

name        ::= /[a-zA-Z_][a-zA-Z0-9_]*(\.[a-zA-Z_][a-zA-Z0-9_]*)*/ ;
int         ::= [ "-" ] /[0-9]+/ ;
decimal     ::= [ "-" ] /[0-9]+\.[0-9]+/ ;
str         ::= /'[^']*'/ | /"[^"]*"/ ;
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
    s --> d[describe]
    i --> e(( ))
    m --> e
    d --> e
    i --> semi([";"]) --> e
    m --> semi
    d --> semi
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
```

### describe

A space is a `name`, as a field is.

```mermaid
flowchart LR
    s(( )) --> kw(["DESCRIBE"]) --> e(( ))
    kw --> sp[space] --> e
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
    s(( )) --> n[name] --> e(( ))
    s --> i[int] --> e
    s --> d[decimal] --> e
    s --> st[str] --> e
    s --> kw(["AND · OR · NOT · IN · BETWEEN"]) --> e
    s --> br(["( · ) · { · } · ,"]) --> e
    s --> op(["= · != · < · <= · > · >= · -"]) --> e
```

### document

```mermaid
flowchart LR
    s(( )) --> o(["{"]) --> f[attributes] --> c(["}"]) --> e(( ))
```

### assignment

Same shape as `document`; only the meaning of a repeated attribute differs (see
[Semantics](#semantics)).

```mermaid
flowchart LR
    s(( )) --> o(["{"]) --> f[attributes] --> c(["}"]) --> e(( ))
```

### attributes

Zero or more `attribute`s, each optionally followed by a comma. Both
`{id=3, age=4}` and `{city='NYC' age=25}` are accepted, as is a trailing comma.

```mermaid
flowchart LR
    s(( )) --> e(( ))
    s --> f[attribute]
    f --> e
    f --> comma([","])
    comma --> e
    comma --> f
    f --> f
```

### attribute

One `key=value`. The key is a `name`: in an assignment, the field it
gives a value.

```mermaid
flowchart LR
    s(( )) --> n[name] --> eq(["="]) --> v[value] --> e(( ))
```

### value

```mermaid
flowchart LR
    s(( )) --> i[int] --> e(( ))
    s --> d[decimal] --> e
    s --> st[str] --> e
    s --> t(["TRUE"]) --> e
    s --> fa(["FALSE"]) --> e
```

### Lexical rules

These mirror the boolean expression grammar's, for documents and
assignments.

`name`:

```mermaid
flowchart LR
    s(( )) --> h[/"a-z A-Z _"/] --> e(( ))
    h --> t[/"a-z A-Z 0-9 _"/] --> e
    t --> t
    h --> dot(["."])
    t --> dot
    dot --> h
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
    s --> o2(["#quot;"]) --> c2(["#quot;"]) --> e
    o2 --> ch2[/"any char except #quot;"/] --> c2
    ch2 --> ch2
```

## Semantics

The parser produces a `Command`:

| Syntax                         | Result                                                          |
|--------------------------------|-----------------------------------------------------------------|
| `INSERT x MATCHING {k=v, …}`   | `Command::Insert { expr: "x", document }`                       |
| `MATCH {k=v …}`                | `Command::Match { assignment }`                                 |
| `DESCRIBE`                     | `Command::Describe { space: None }`                             |
| `DESCRIBE name`                | `Command::Describe { space: Some("name") }`                     |

The parts map as follows:

| Syntax        | Result                                                            |
|---------------|-------------------------------------------------------------------|
| `expr_source` | its exact source text, from the first token to the last           |
| `document`    | `Document`, attributes in the order written                           |
| `assignment`  | `Vec<KeyValue<&str>>`, attributes in the order written                |
| `int`         | `Value::Integer`                                                  |
| `decimal`     | `Value::Decimal`, its digits and places as written                |
| `str`         | `Value::String`, without the quotes                               |

A repeated key means different things in the two attribute lists:

| Where        | `{tag='a' tag='b'}`                                        |
|--------------|------------------------------------------------------------|
| `document`   | error: `CommandError::DuplicateAttribute`, naming `tag`        |
| `assignment` | a multi-valued field: `tag` has both `'a'` and `'b'`   |

### What `DESCRIBE` prints

A space's schema gives each field one type, `integer`, `string`,
`boolean` or `decimal(s)`, a decimal with `s` places, its scale: see the
expression grammar's notes. It
starts empty and grows as `INSERT`s name new fields; an `INSERT` that
compares a field with values of another type is rejected. `DESCRIBE`
prints the schema of the session's space, or of the space it names, with
fields in name order:

```text
default> INSERT city='NYC' AND age=25 AND price < 9.99 MATCHING {id=3}
<<inserted
default> DESCRIBE;
<<{
    fields={
        age=(integer)
        city=(string)
        price=(decimal(2))
    }
}
```

`DESCRIBE name` reads a space that's already open and never creates one: a
space nothing has opened is an error, `no space named name`.

## Lexical notes and limitations

- **Keywords are case-insensitive and reserved.** `INSERT`, `MATCH`,
  `MATCHING`, `DESCRIBE`, `AND`, `OR`, `NOT`, `IN`, `BETWEEN`, `TRUE`, and
  `FALSE` are all tokens of this grammar, in any case (`insert … matching`
  is `INSERT … MATCHING`), so none of them, in any case, can be a key in a
  document or assignment, or a space name. `INSERT`, `MATCH`, `MATCHING`, and
  `DESCRIBE` also can't appear inside an `INSERT` expression.
- **The expression is lexed, then parsed.** Any run of `expr_token`s ends the
  expression at `MATCHING`; the boolean expression grammar then rejects what
  it doesn't accept, such as `INSERT city='NYC' age>=3 MATCHING {id=3}`
  (no `AND`). Because it is lexed first, a string such as
  `'MATCHING'` inside the expression does not end it.
- **Errors inside the expression** are command parse errors
  (`CommandError::Expr` for the expression grammar's own errors), with
  positions in the command.
- **Values** are integers, decimals, strings and booleans (`TRUE`, `FALSE`). Sets such as `{1, 2}` can't be a
  document or assignment value; repeat the field in an assignment instead.
- **Integers** are non-negative decimal `i64` values. A literal that overflows
  `i64` is a parse error (`CommandError::IntegerOverflow`). `-` is only a
  token inside an expression.
- **Decimals** are `[0-9]+\.[0-9]+`, with 18 digits and 18 places at most
  (`CommandError::Decimal`): see the expression grammar's notes. On a
  decimal field, an integer value is a decimal, so `MATCH {price=10}`
  finds what `price = 10.0` matches, and a `MATCH` value with a nonzero
  digit past the field's scale is an error. A document keeps its decimals
  as written, places and all: `{price=12.50}` prints as `{price=12.50}`.
- **Strings** are single- or double-quoted, with no escape sequences. A
  string can't contain its own quote, but may contain the other:
  `"it's"`, `'say "hi"'`.
- **Names** may have segments joined by `.`, each starting with a letter
  or `_`: `device.geo.country`. A dot that doesn't join two segments is an
  error (`a.`, `a..b`, `a.1`).
- **Not yet supported:** more than one command per parse.

[boolean_expr]: boolean_expr.md
