# Boolean Expression Grammar

This is the reference for the expression language defined in
[`src/core/expr/grammar.lalrpop`](../src/core/expr/grammar.lalrpop).
The grammar is compiled by [LALRPOP](https://github.com/lalrpop/lalrpop) into
`grammar::ExprParser` (plus parsers for each `pub` sub-rule, used mainly in
tests). The `INSERT` and `MATCH` commands have a separate grammar; see
[Command Grammar][commands].

```rust,ignore
let expr = grammar::ExprParser::new()
    .parse("(age=3 OR age=4) AND event_id IN {'purchase','visit'}")?;
```

## Overview

An expression combines **clauses** with `AND`, `OR`, `NOT`, and parentheses.
A clause compares a **field** with a **value** or a **set** of values.

```text
city = 'NYC' AND NOT (age = 3 OR age IN {40, 50})
```

| Precedence | Operator | Associativity |
|------------|----------|---------------|
| 1 (lowest) | `OR`     | left          |
| 2          | `AND`    | left          |
| 3          | `NOT`    | prefix        |
| 4 (highest)| `( … )`  | grouping      |

So `a=1 OR b=2 AND NOT c=3` parses as `a=1 OR (b=2 AND (NOT c=3))`.

## EBNF

ISO/W3C-style EBNF. Terminals are quoted; regular expressions give the lexical
form of `field`, `int`, and `str`. LALRPOP's default lexer skips whitespace
between tokens.

```ebnf
expr        ::= expr "OR" and_expr
              | and_expr ;

and_expr    ::= and_expr "AND" unary_expr
              | unary_expr ;

unary_expr  ::= "NOT" unary_expr
              | primary ;

primary     ::= "(" expr ")"
              | clause ;

clause      ::= field "IN" value_set
              | field "NOT" "IN" value_set
              | field eq_op values
              | values eq_op field ;

eq_op       ::= "=" | "!=" ;

values      ::= value | value_set ;

value_set   ::= "{" [ value { "," value } [ "," ] ] "}" ;

value       ::= int | str ;

field       ::= /[a-zA-Z_][a-zA-Z0-9_]*/ ;
int         ::= /[0-9]+/ ;
str         ::= /'[^']*'/ ;
```

The left-recursive `expr` and `and_expr` rules are equivalent to:

```ebnf
expr        ::= and_expr { "OR" and_expr } ;
and_expr    ::= unary_expr { "AND" unary_expr } ;
```

## Railroad diagrams

These are Mermaid flowcharts drawn as railroad diagrams. Read each one left to
right from the start dot to the end dot, along any path. Rounded (stadium)
nodes are literal tokens, rectangles are other rules, and slanted nodes are
character classes. A path that loops back means the item can repeat.

### expr

Iterative form of `expr ::= expr "OR" and_expr | and_expr`:

```mermaid
flowchart LR
    s(( )) --> a[and_expr] --> e(( ))
    a --> op(["OR"]) --> a
```

### and_expr

```mermaid
flowchart LR
    s(( )) --> u[unary_expr] --> e(( ))
    u --> op(["AND"]) --> u
```

### unary_expr

`NOT` may repeat: `NOT NOT a = 1` is valid.

```mermaid
flowchart LR
    s(( )) --> p[primary] --> e(( ))
    s --> n(["NOT"]) --> p
    n --> n
```

### primary

```mermaid
flowchart LR
    s(( )) --> l(["("]) --> x[expr] --> r([")"]) --> e(( ))
    s --> c[clause] --> e
```

### clause

A clause always pairs exactly one field with values; the field may be written
on either side of `=` or `!=`.

```mermaid
flowchart LR
    s(( )) --> f[field]
    f --> in(["IN"])
    f --> not(["NOT"]) --> in
    in --> set[value_set] --> e(( ))
    f --> op1[eq_op] --> vs1[values] --> e
    s --> vs2[values] --> op2[eq_op] --> f2[field] --> e
```

### eq_op

```mermaid
flowchart LR
    s(( )) --> eq(["="]) --> e(( ))
    s --> ne(["!="]) --> e
```

### values

```mermaid
flowchart LR
    s(( )) --> v[value] --> e(( ))
    s --> set[value_set] --> e
```

### value_set

Empty sets (`{}`) and a trailing comma (`{1, 2,}`) are both accepted.

```mermaid
flowchart LR
    s(( )) --> o(["{"])
    o --> c(["}"]) --> e(( ))
    o --> v[value]
    v --> c
    v --> comma([","])
    comma --> v
    comma --> c
```

### value

```mermaid
flowchart LR
    s(( )) --> i[int] --> e(( ))
    s --> st[str] --> e
```

### Lexical rules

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

The parser produces a `BooleanExpr`: its tree as a flat list of ops in
post-order (each op after its operands), and the attributes it names, each
with the type of the values it is compared with. The rules append ops as
they reduce, so building the tree allocates one vector however many
operators it has.

| Syntax         | Ops appended                             |
|----------------|------------------------------------------|
| `a OR b`       | `a`'s, `b`'s, then `Or(2)`               |
| `a AND b`      | `a`'s, `b`'s, then `And(2)`              |
| `NOT a`        | `a`'s, then `Not`                        |
| `( a )`        | `a`'s (parentheses only group)           |
| clause         | `Term(..)`                               |

Chains like `a OR b OR c` come out as one n-ary op, `Or(3)`, so tree depth
grows only with parentheses and `NOT`. `NOT (a AND b) OR c` is
`[Term(a), Term(b), And(2), Not, Term(c), Or(2)]`.

Each clause becomes a term with `In` or `NotIn` semantics, with the field
on the left. A term names its attribute by id, an index into the
expression's attributes in the order first written, so each name is stored
once however many terms use it. Normalization looks the names back up when
it builds the DNF's `Term`s.

| Clause              | Term                     |
|---------------------|--------------------------|
| `f IN {v1, v2}`     | `f In [v1, v2]`          |
| `f NOT IN {v1, v2}` | `f NotIn [v1, v2]`       |
| `f = v`, `v = f`    | `f In [v]`               |
| `f != v`, `v != f`  | `f NotIn [v]`            |
| `f = {v1, v2}`      | `f In [v1, v2]`          |
| `f != {v1, v2}`     | `f NotIn [v1, v2]`       |
| `{v1, v2} != f`     | `f NotIn [v1, v2]`       |

Each attribute has one type, `Integer` or `String`, taken from the values
it is compared with across the whole expression. An attribute compared with
no values, as in `f IN {}`, is `ExprError::NoValues`, and one compared with
both integers and strings, as in `f = 1 OR f = 'x'`, is
`ExprError::MixedTypes`. Both surface as `ParseError::User` for the whole
expression, with no location.

## Lexical notes and limitations

- **Keywords are uppercase and reserved.** `AND`, `OR`, `NOT`, and `IN` must
  be written in uppercase. Lowercase `and` lexes as a field name and is a
  syntax error. Because LALRPOP gives literal tokens priority over regex
  tokens, these words can't be used as field names.
- **Strings** are single-quoted, with no escape sequences. A string can't
  contain `'`.
- **Integers** are non-negative decimal `i64` values. `-3` doesn't lex
  (#4). A literal that overflows `i64` is a parse error
  (`ExprError::IntegerOverflow`).
- **Clauses without exactly one field** are rejected by the grammar with a
  specific error rather than a generic syntax error: `3 = 4` is
  `ExprError::NoField` and `age = state` is `ExprError::TwoFields`. Both
  surface as `ParseError::User` and hold the clause as written. These two
  shapes are matched by grammar rules that exist only to report them; they
  are not part of the `clause` EBNF above.
- **Ordering comparisons** (`<`, `<=`, `>`, `>=`) aren't supported yet, even
  though the README uses them (#4).

[commands]: commands.md
