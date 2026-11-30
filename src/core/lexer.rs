//! The tokenizer both grammars share, in place of lalrpop's built-in lexer.
//!
//! lalrpop's lexer is a regex set run by a lazy DFA, and it starts every
//! parse with an empty DFA cache, so each command rebuilt its DFA states:
//! about 55% of an `INSERT`, end to end. These tokens are
//! simple enough to scan by hand.
//!
//! It follows the rules of the lexer it replaces: whitespace separates
//! tokens, the longest match wins (`MATCHING` over `MATCH`, `!=` over `!`),
//! and a word is a keyword only if it is exactly one; `MATCHES` is a name.
//! Keywords are case-insensitive, as in SQL: `match`, `Match` and `MATCH`
//! are the same token.

use std::fmt;

/// A token, borrowing its text from the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tok<'i> {
    Describe,
    Insert,
    Matching,
    Match,
    And,
    Or,
    Not,
    In,
    Between,
    True,
    False,
    /// `[a-zA-Z_][a-zA-Z0-9_]*`, then any number of `.` and another such
    /// segment, that isn't a keyword: `age`, `device.geo.country`.
    Ident(&'i str),
    /// `[0-9]+`, as written.
    Int(&'i str),
    /// `[0-9]+\.[0-9]+`, as written: `12.50`. A point with no digit after
    /// it isn't part of the number, so `1.` and `.5` don't lex.
    Decimal(&'i str),
    /// `'[^']*'` or `"[^"]*"`, without the quotes.
    Str(&'i str),
    LBrace,
    RBrace,
    LParen,
    RParen,
    Comma,
    Semi,
    Eq,
    NotEq,
    Lt,
    Le,
    Gt,
    Ge,
    Minus,
}

/// The keywords of the expression grammar, in any case. A name may be any
/// other word.
/// `TRUE` and `FALSE` are boolean values, so neither can be a name.
pub const EXPR_KEYWORDS: &[(&str, Tok<'static>)] = &[
    ("AND", Tok::And),
    ("OR", Tok::Or),
    ("NOT", Tok::Not),
    ("IN", Tok::In),
    ("BETWEEN", Tok::Between),
    ("TRUE", Tok::True),
    ("FALSE", Tok::False),
];

/// The command grammar's keywords: the expression ones, which it lexes inside
/// an `INSERT`, plus its own. Spelled here in uppercase, as tokens display,
/// but matched in any case.
pub const COMMAND_KEYWORDS: &[(&str, Tok<'static>)] = &[
    ("AND", Tok::And),
    ("OR", Tok::Or),
    ("NOT", Tok::Not),
    ("IN", Tok::In),
    ("BETWEEN", Tok::Between),
    ("TRUE", Tok::True),
    ("FALSE", Tok::False),
    ("DESCRIBE", Tok::Describe),
    ("INSERT", Tok::Insert),
    ("MATCHING", Tok::Matching),
    ("MATCH", Tok::Match),
];

/// A character that starts no token, or an unterminated string, at byte
/// offset `at`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("invalid token at {at}")]
pub struct LexError {
    pub at: usize,
}

/// Yields `(start, token, end)` byte spans, as lalrpop expects. A grammar
/// maps the errors into its own error type.
pub struct Lexer<'i> {
    input: &'i str,
    pos: usize,
    keywords: &'static [(&'static str, Tok<'static>)],
}

impl<'i> Lexer<'i> {
    pub fn new(
        input: &'i str,
        keywords: &'static [(&'static str, Tok<'static>)],
    ) -> Self {
        Self {
            input,
            pos: 0,
            keywords,
        }
    }

    /// Length of the run of bytes from `from` that satisfy `f`.
    fn run(&self, from: usize, f: impl Fn(u8) -> bool) -> usize {
        self.input.as_bytes()[from..]
            .iter()
            .take_while(|&&b| f(b))
            .count()
    }

    /// Length of the name from `from`: a segment, `[a-zA-Z_][a-zA-Z0-9_]*`,
    /// then each `.` that another segment follows, with that segment. A `.`
    /// that none follows isn't the name's, so `a.` lexes `a` and then fails
    /// at the `.`, as does `a..b`.
    fn name(&self, from: usize) -> usize {
        let bytes = self.input.as_bytes();
        let segment = |at: usize| match bytes.get(at) {
            Some(b) if b.is_ascii_alphabetic() || *b == b'_' => {
                self.run(at, |b| b.is_ascii_alphanumeric() || b == b'_')
            }
            _ => 0,
        };
        let mut len = segment(from);
        while bytes.get(from + len) == Some(&b'.') {
            match segment(from + len + 1) {
                0 => break,
                n => len += 1 + n,
            }
        }
        len
    }
}

impl<'i> Iterator for Lexer<'i> {
    type Item = Result<(usize, Tok<'i>, usize), LexError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.pos += self.run(self.pos, |b| b.is_ascii_whitespace());
        let start = self.pos;
        let rest = &self.input.as_bytes()[start..];
        let &first = rest.first()?;
        let second = rest.get(1).copied();

        let (tok, len) = match first {
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                let len = self.name(start);
                let word = &self.input[start..start + len];
                let keyword = self
                    .keywords
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case(word));
                (keyword.map_or(Tok::Ident(word), |&(_, tok)| tok), len)
            }
            b'0'..=b'9' => {
                let digits = |from| self.run(from, |b| b.is_ascii_digit());
                let whole = digits(start);
                let point = start + whole;
                let after = point + 1;
                let fraction = match self.input.as_bytes().get(point) {
                    Some(b'.') => digits(after),
                    _ => 0,
                };
                if fraction > 0 {
                    let len = whole + 1 + fraction;
                    (Tok::Decimal(&self.input[start..start + len]), len)
                } else {
                    (Tok::Int(&self.input[start..point]), whole)
                }
            }
            quote @ (b'\'' | b'"') => {
                match rest[1..].iter().position(|&b| b == quote) {
                    Some(n) => {
                        (Tok::Str(&self.input[start + 1..start + 1 + n]), n + 2)
                    }
                    None => return Some(Err(LexError { at: start })),
                }
            }
            b'!' if second == Some(b'=') => (Tok::NotEq, 2),
            b'<' if second == Some(b'=') => (Tok::Le, 2),
            b'>' if second == Some(b'=') => (Tok::Ge, 2),
            b'<' => (Tok::Lt, 1),
            b'>' => (Tok::Gt, 1),
            b'=' => (Tok::Eq, 1),
            b'{' => (Tok::LBrace, 1),
            b'}' => (Tok::RBrace, 1),
            b'(' => (Tok::LParen, 1),
            b')' => (Tok::RParen, 1),
            b',' => (Tok::Comma, 1),
            b';' => (Tok::Semi, 1),
            b'-' => (Tok::Minus, 1),
            _ => return Some(Err(LexError { at: start })),
        };
        self.pos = start + len;
        Some(Ok((start, tok, self.pos)))
    }
}

/// As written in the source, so parse errors quote what the user typed;
/// except that a keyword shows in uppercase, however it was written.
impl fmt::Display for Tok<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Tok::Describe => "DESCRIBE",
            Tok::Insert => "INSERT",
            Tok::Matching => "MATCHING",
            Tok::Match => "MATCH",
            Tok::And => "AND",
            Tok::Or => "OR",
            Tok::Not => "NOT",
            Tok::In => "IN",
            Tok::Between => "BETWEEN",
            Tok::True => "TRUE",
            Tok::False => "FALSE",
            Tok::Ident(s) | Tok::Int(s) | Tok::Decimal(s) => s,
            // In the quotes it was written with, unless it holds a `'`.
            Tok::Str(s) if s.contains('\'') => return write!(f, "\"{s}\""),
            Tok::Str(s) => return write!(f, "'{s}'"),
            Tok::LBrace => "{",
            Tok::RBrace => "}",
            Tok::LParen => "(",
            Tok::RParen => ")",
            Tok::Comma => ",",
            Tok::Semi => ";",
            Tok::Eq => "=",
            Tok::NotEq => "!=",
            Tok::Lt => "<",
            Tok::Le => "<=",
            Tok::Gt => ">",
            Tok::Ge => ">=",
            Tok::Minus => "-",
        };
        f.write_str(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lex(input: &str) -> Result<Vec<Tok<'_>>, LexError> {
        Lexer::new(input, COMMAND_KEYWORDS)
            .map(|r| r.map(|(_, t, _)| t))
            .collect()
    }

    #[test]
    fn longest_match_and_exact_keywords() {
        assert_eq!(
            lex("MATCHING MATCH MATCHES matches IN INX").unwrap(),
            vec![
                Tok::Matching,
                Tok::Match,
                Tok::Ident("MATCHES"),
                Tok::Ident("matches"),
                Tok::In,
                Tok::Ident("INX"),
            ]
        );
    }

    #[test]
    fn operators_strings_and_numbers() {
        assert_eq!(
            lex("a!=1 b<=2 c>=3 d<4 e>5 f='x y' {1,2};()").unwrap(),
            vec![
                Tok::Ident("a"),
                Tok::NotEq,
                Tok::Int("1"),
                Tok::Ident("b"),
                Tok::Le,
                Tok::Int("2"),
                Tok::Ident("c"),
                Tok::Ge,
                Tok::Int("3"),
                Tok::Ident("d"),
                Tok::Lt,
                Tok::Int("4"),
                Tok::Ident("e"),
                Tok::Gt,
                Tok::Int("5"),
                Tok::Ident("f"),
                Tok::Eq,
                Tok::Str("x y"),
                Tok::LBrace,
                Tok::Int("1"),
                Tok::Comma,
                Tok::Int("2"),
                Tok::RBrace,
                Tok::Semi,
                Tok::LParen,
                Tok::RParen,
            ]
        );
    }

    /// `TRUE` and `FALSE` are booleans in any case; `TRUEX` is a name.
    #[test]
    fn booleans_are_keywords() {
        for keywords in [EXPR_KEYWORDS, COMMAND_KEYWORDS] {
            let toks: Vec<_> =
                Lexer::new("TRUE FALSE True false TRUEX", keywords)
                    .map(|r| r.unwrap().1)
                    .collect();
            assert_eq!(
                toks,
                vec![
                    Tok::True,
                    Tok::False,
                    Tok::True,
                    Tok::False,
                    Tok::Ident("TRUEX"),
                ]
            );
        }
    }

    #[test]
    fn digits_a_point_and_digits_are_a_decimal() {
        assert_eq!(
            lex("12.50 0.000001 -3.5").unwrap(),
            vec![
                Tok::Decimal("12.50"),
                Tok::Decimal("0.000001"),
                Tok::Minus,
                Tok::Decimal("3.5"),
            ]
        );
    }

    /// A point needs digits on both sides to make a decimal.
    #[test]
    fn a_point_without_digits_after_it_isnt_part_of_a_number() {
        assert!(lex("1.").is_err());
        assert!(lex(".5").is_err());
        assert_eq!(lex("1e3").unwrap(), vec![Tok::Int("1"), Tok::Ident("e3")]);
    }

    #[test]
    fn digits_then_letters_are_two_tokens() {
        assert_eq!(
            lex("12ab").unwrap(),
            vec![Tok::Int("12"), Tok::Ident("ab")]
        );
    }

    #[test]
    fn spans_are_byte_offsets() {
        let spans: Vec<_> = Lexer::new(" ab  'c' ", EXPR_KEYWORDS)
            .map(|r| r.map(|(l, _, r)| (l, r)))
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(spans, vec![(1, 3), (5, 8)]);
    }

    /// Every keyword lexes the same in lowercase, uppercase and mixed case.
    #[test]
    fn keywords_are_case_insensitive() {
        for &(word, tok) in COMMAND_KEYWORDS {
            let lower = word.to_ascii_lowercase();
            let mut mixed = lower.clone();
            mixed[..1].make_ascii_uppercase();
            for text in [word, &lower, &mixed] {
                assert_eq!(lex(text).unwrap(), vec![tok], "{text}");
            }
        }
    }

    #[test]
    fn match_is_a_field_in_expressions() {
        let toks: Vec<_> = Lexer::new("MATCH match IN", EXPR_KEYWORDS)
            .map(|r| r.unwrap().1)
            .collect();
        assert_eq!(
            toks,
            vec![Tok::Ident("MATCH"), Tok::Ident("match"), Tok::In]
        );
    }

    /// `BETWEEN` is a keyword in both grammars, in any case, and only as a
    /// whole word.
    #[test]
    fn between_is_a_keyword() {
        for keywords in [EXPR_KEYWORDS, COMMAND_KEYWORDS] {
            let toks: Vec<_> =
                Lexer::new("BETWEEN between Between between_us", keywords)
                    .map(|r| r.unwrap().1)
                    .collect();
            assert_eq!(
                toks,
                vec![
                    Tok::Between,
                    Tok::Between,
                    Tok::Between,
                    Tok::Ident("between_us"),
                ]
            );
        }
    }

    /// A name's segments are joined by single dots, each starting as a name
    /// does; the dots make it no keyword.
    #[test]
    fn names_may_have_dotted_segments() {
        assert_eq!(
            lex("device.geo.country _a.b_2.C3 user.AND x.MATCH").unwrap(),
            vec![
                Tok::Ident("device.geo.country"),
                Tok::Ident("_a.b_2.C3"),
                Tok::Ident("user.AND"),
                Tok::Ident("x.MATCH"),
            ]
        );
    }

    /// A dot must join two segments: one at the end, doubled, or before a
    /// digit isn't a name's.
    #[test]
    fn a_dot_that_joins_no_segments_is_an_error() {
        assert_eq!(lex("a. = 1"), Err(LexError { at: 1 }));
        assert_eq!(lex("a..b"), Err(LexError { at: 1 }));
        assert_eq!(lex("a.1"), Err(LexError { at: 1 }));
        assert_eq!(lex(".a"), Err(LexError { at: 0 }));
    }

    /// Either quote delimits a string, and the other may appear inside it.
    #[test]
    fn strings_take_either_quote() {
        assert_eq!(
            lex(r#"'VA' "MD" "it's" 'say "hi"'"#).unwrap(),
            vec![
                Tok::Str("VA"),
                Tok::Str("MD"),
                Tok::Str("it's"),
                Tok::Str("say \"hi\""),
            ]
        );
        assert_eq!(lex(r#"a = "open'"#), Err(LexError { at: 4 }));
    }

    #[test]
    fn errors_report_their_offset() {
        assert_eq!(lex("a = #3"), Err(LexError { at: 4 }));
        assert_eq!(lex("a = 'open"), Err(LexError { at: 4 }));
        assert_eq!(lex("a ! b"), Err(LexError { at: 2 }));
    }
}
