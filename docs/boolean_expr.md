# Boolean Expression Grammar

This is the reference for the expression language defined in
[`src/core/expr/grammar.lalrpop`](../src/core/expr/grammar.lalrpop).
The grammar is compiled by [LALRPOP](https://github.com/lalrpop/lalrpop) into
`grammar::ExprParser` (plus `grammar::ClauseParser`, for tests). The `INSERT` and `MATCH` commands have a separate grammar; see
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
              | values eq_op field
              | field cmp_op number
              | number cmp_op field
              | field [ "NOT" ] "BETWEEN" number "AND" number
              | field ;

eq_op       ::= "=" | "!=" ;

cmp_op      ::= "<" | "<=" | ">" | ">=" ;

values      ::= value | value_set ;

value_set   ::= "{" [ value { "," value } [ "," ] ] "}" ;

value       ::= number | str | "TRUE" | "FALSE" ;

number      ::= int | decimal ;

field       ::= /[a-zA-Z_][a-zA-Z0-9_]*(\.[a-zA-Z_][a-zA-Z0-9_]*)*/ ;
int         ::= [ "-" ] /[0-9]+/ ;
decimal     ::= [ "-" ] /[0-9]+\.[0-9]+/ ;
str         ::= /'[^']*'/ | /"[^"]*"/ ;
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

A clause always pairs exactly one field with values; the field may be
written on either side of `=`, `!=` or an ordering comparison. `BETWEEN`
takes the field first. A field alone is shorthand for `field = TRUE`.

```mermaid
flowchart LR
    s(( )) --> f[field]
    f --> in(["IN"])
    f --> not(["NOT"]) --> in
    f --> bt(["BETWEEN"]) --> lo[int] --> bta(["AND"]) --> hi[int] --> e
    not --> bt
    in --> set[value_set] --> e(( ))
    f --> op1[eq_op] --> vs1[values] --> e
    s --> vs2[values] --> op2[eq_op] --> f2[field] --> e
    f --> op3[cmp_op] --> i1[int] --> e
    s --> i2[int] --> op4[cmp_op] --> f2
    f --> e
```

### eq_op

```mermaid
flowchart LR
    s(( )) --> eq(["="]) --> e(( ))
    s --> ne(["!="]) --> e
```

### cmp_op

```mermaid
flowchart LR
    s(( )) --> lt(["<"]) --> e(( ))
    s --> le(["<="]) --> e
    s --> gt([">"]) --> e
    s --> ge([">="]) --> e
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
    s --> d[decimal] --> e
    s --> st[str] --> e
    s --> t(["TRUE"]) --> e
    s --> fa(["FALSE"]) --> e
```

### Lexical rules

`field`:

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

`decimal`:

```mermaid
flowchart LR
    s(( )) --> d[/"0-9"/] --> p(["."]) --> f[/"0-9"/] --> e(( ))
    d --> d
    f --> f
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

The parser produces a `BooleanExpr`: its tree as a flat list of ops in
post-order (each op after its operands). The rules append ops as they
reduce, so building the tree allocates one vector however many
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

The grammar builds every clause directly as a `Term` with `In` or `NotIn`
semantics, with the field on the left. An ordering comparison becomes
membership in a range of integers, or of a decimal field's units, its
values counted in `10^-scale`:

| Clause                  | Term                     |
|-------------------------|--------------------------|
| `f IN {v1, v2}`         | `f In [v1, v2]`          |
| `f NOT IN {v1, v2}`     | `f NotIn [v1, v2]`       |
| `f = v`, `v = f`        | `f In [v]`               |
| `f != v`, `v != f`      | `f NotIn [v]`            |
| `f = {v1, v2}`          | `f In [v1, v2]`          |
| `f != {v1, v2}`         | `f NotIn [v1, v2]`       |
| `{v1, v2} != f`         | `f NotIn [v1, v2]`       |
| `f > 20`, `20 < f`      | `f In [21, MAX]`         |
| `f >= 20`               | `f In [20, MAX]`         |
| `f < 20`                | `f In [MIN, 19]`         |
| `f <= 20`               | `f In [MIN, 20]`         |
| `f BETWEEN 3 AND 7`     | `f In [3, 7]`            |
| `f NOT BETWEEN 3 AND 7` | `f NotIn [3, 7]`         |
| `f BETWEEN 7 AND 3`     | `f In []`                |
| `f > 9.5`               | `f In [951, MAX]` on a field of scale 2 |
| `f BETWEEN 9.99 AND 10.01` | `f In [999, 1001]` on a field of scale 2 |
| `f`                     | `f In [TRUE]`            |
| `NOT f`                 | `f NotIn [TRUE]`, after normalization |

## Lexical notes and limitations

- **Keywords are case-insensitive and reserved.** `AND`, `OR`, `NOT`, `IN`,
  `BETWEEN`, `TRUE` and `FALSE` may be written in any case, as in SQL:
  `and`, `And` and `AND` are the same keyword, and `true` is `TRUE`. So
  none of these words, in any case, can be a field name. A dotted name is
  one word, so `user.in` is a field, and only a whole word is a keyword:
  `between_us` is a field. Errors show keywords in uppercase.
- **Booleans** are `TRUE` and `FALSE`, a type of their own: `TRUE` is
  neither `1` nor `'TRUE'`. A field alone, as in `done AND NOT late`, is
  `done = TRUE AND NOT late = TRUE`. `NOT late` excludes `late = TRUE`, so
  it holds when `late` is `FALSE` or missing; `late = FALSE` holds only
  when an assignment says so. Booleans can't be ordered
  (`ExprError::CannotOrderBoolean`).
- **Strings** are single- or double-quoted, with no escape sequences. A
  string can't contain its own quote, but may contain the other:
  `"it's"`, `'say "hi"'`.
- **Names** may have segments joined by `.`, each starting with a letter
  or `_`: `device.geo.country`. A dot that doesn't join two segments is an
  error (`a.`, `a..b`, `a.1`).
- **Integers** are decimal `i64` values with an optional `-`, from
  `-9223372036854775808` to `9223372036854775807`. The `-` is its own token,
  so `- 3` is also `-3`. A literal outside that range is a parse error
  (`ExprError::IntegerOverflow`).
- **Decimals** are fixed-point, `[0-9]+\.[0-9]+` with an optional `-`:
  `12.5`, `-0.25`, `0.000000001`, kept exactly as written: up to 18
  digits, leading zeros aside, and up to 18 places. More is a parse error
  (`DecimalError::OutOfRange`). `1.`, `.5` and `1e3` aren't decimals. A
  field's first value decides its type, as for any other: write `10.0`,
  not `10`, to make a decimal field.
  - **A decimal field has a scale**, the places its values are stored
    at: the most places written for the field in the `INSERT` that adds
    it, trailing zeros included, so `price = 12.50` makes `decimal(2)` and
    `price > 9.5 AND price < 20.125` makes `decimal(3)`. It never changes.
    The index stores each value as an `i64` count of `10^-scale`, so a
    field of scale `s` ranges over about ±9.2 × 10^(18 − s), and `DESCRIBE`
    shows the scale: `price=(decimal(2))`.
  - **On a decimal field, an integer is a decimal**: `price = 10` is
    `price = 10.00`. A decimal on an integer field is a type mismatch. A
    set with a decimal in it makes its integers decimals too.
  - **A nonzero digit past the field's scale** is an error in a set, `=`,
    a `MATCH` or a document value, since no value of the field can equal
    it: `12.505` on a field of scale 2. Trailing zeros are fine: `12.500`
    is `12.50`. In an ordering comparison or `BETWEEN`, the bound rounds
    to the scale the way that keeps the meaning: on a field of scale 2,
    `x < 1.005` is `x <= 1.00`, and `x >= 1.005` is `x >= 1.01`.
  - **A strict integer bound keeps its meaning** on a decimal field:
    `price > 9` holds for `9.5`. The comparison remembers it was strict
    until the field's type is known, then becomes `[9.01, MAX]` on a field
    of scale 2.
  - **Printed as written**, with its places: `12.50` stays `12.50`. Equal
    decimals are equal whatever their places: `12.5` matches `12.50`.
- **Clauses without exactly one field** are rejected by the grammar with a
  specific error rather than a generic syntax error: `3 = 4` is
  `ExprError::NoField` and `age = state` is `ExprError::TwoFields`. Both
  surface as `ParseError::User` and hold the clause as written. These two
  shapes are matched by grammar rules that exist only to report them; they
  are not part of the `clause` EBNF above.
- **Ordering comparisons** (`<`, `<=`, `>`, `>=`) compare a field with a
  number. A string is a parse error (`ExprError::CannotOrderString`), as are
  `age < height` (`TwoFields`) and `3 < 4` (`NoField`). A comparison
  nothing satisfies, such as `age > 9223372036854775807`, is `age IN {}`.
- **Comparisons on one field aren't intersected.** `age > 20 AND age < 30`
  is two ranges, `[21, MAX]` and `[MIN, 29]`, each needing some value of
  `age`, so an assignment with `age=10` and `age=40` satisfies it, just as
  `tag = 'a' AND tag = 'b'` needs two values. `NOT age > 20` is
  `age NotIn [21, MAX]`, so it also holds when `age` is missing.
- **`BETWEEN` is one range.** `age BETWEEN 3 AND 7` is `age In [3, 7]`,
  both ends included: a single value of `age` must be from 3 to 7, so
  `age=1` and `age=9` together don't satisfy it, unlike
  `age >= 3 AND age <= 7`. It is also one term, so it adds 1 to `k`, and
  posts 5 single values rather than two one-sided ranges. The bounds are
  numbers, both decimals if either is, at the larger of their places (a
  string is
  `ExprError::CannotOrderString`); `lo > hi` is
  `age In []`, which nothing satisfies, as in SQL. `age NOT BETWEEN 3 AND 7`
  is `age NotIn [3, 7]`, which holds when `age` is missing, as does
  `NOT (age BETWEEN 3 AND 7)`. The `AND` inside `BETWEEN` is part of the
  clause; the next one is a conjunction, so
  `age BETWEEN 3 AND 7 AND city = 'NYC'` is two terms.

[commands]: commands.md
