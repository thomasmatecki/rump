//! Requests from their wire form: a [`wire::Request`](super::Request)
//! message to the [`Request`] the server runs, the same one a parsed
//! command converts to. A `MATCH` borrows its keys and values from the
//! message, as a text `MATCH` borrows from the text; an `INSERT` is copied
//! out, since the server stores it.
//!
//! A message can come from any client, so decoding checks what the grammar
//! guarantees for text: the expression's shape, one term per `Term` op,
//! one name or id per term, non-empty ranges, a value for every attribute,
//! and unique keys in a document. Types aren't checked here; the space
//! checks them against its schema, as it does for text.

use crate::core::assignment::KeyValue;
use crate::core::decimal::{Decimal, MAX_PLACES};
use crate::core::document::{Document, DuplicateAttribute};
use crate::core::expr::ast::{BooleanExpr, ExprBuilder};
use crate::core::expr::error::ExprError;
use crate::core::request::{FieldRef, Request};
use crate::core::schema::FieldId;
use crate::core::term::{Interval, Scale, Term};
use crate::core::value::{Value, ValueRef};
use crate::core::wire;

/// Why a message isn't a command the server can run.
#[derive(Debug, PartialEq, thiserror::Error)]
pub enum DecodeError {
    /// The bytes aren't a valid `Request` buffer.
    #[error("invalid message: {0}")]
    Invalid(#[from] flatbuffers::InvalidFlatbuffer),
    /// No command, or one this server doesn't know, such as one added to
    /// the schema after it was built.
    #[error("message has no command this server knows")]
    UnknownCommand,
    /// A `Hello` where a command was expected: it only opens a connection.
    #[error("Hello only opens a connection")]
    UnexpectedHello,
    /// A connection's first request isn't `Hello`.
    #[error("a connection must open with Hello")]
    ExpectedHello,
    /// An op kind this server doesn't know.
    #[error("op {at} has unknown kind {kind}")]
    UnknownOp { at: usize, kind: u8 },
    /// `terms` doesn't have one entry per `Term` op.
    #[error("expression has {ops} term ops but {terms} terms")]
    TermCount { ops: usize, terms: usize },
    /// A range with `lo > hi`.
    #[error("range [{lo}, {hi}] is empty")]
    EmptyRange { lo: i64, hi: i64 },
    /// `range_forms` with other than one entry per range.
    #[error("{forms} range forms for {ranges} ranges")]
    RangeForms { forms: usize, ranges: usize },
    /// A `RangeOpen` this build doesn't know.
    #[error("unknown range end {0}")]
    UnknownRangeOpen(u8),
    /// Digits and places that make no [`Decimal`]: more than 18 of either.
    #[error("no decimal has digits {digits} at {places} places")]
    BadDecimal { digits: i64, places: u8 },
    /// A document or assignment attribute with no value.
    #[error("attribute {0} has no value")]
    NoValue(String),
    /// An attribute with more than one of an integer, a string and a boolean.
    #[error("attribute {0} has two values")]
    TwoValues(String),
    /// A `MATCH` attribute or an `INSERT` term by id, but no epoch to say
    /// which ids.
    #[error("fields by id need the epoch they're from")]
    NoEpoch,
    /// An `INSERT` term with neither or both of a key and an id.
    #[error("term {at} needs exactly one of a key and an id")]
    TermKey { at: usize },
    #[error(transparent)]
    Expr(#[from] ExprError),
    #[error(transparent)]
    Duplicate(#[from] DuplicateAttribute),
}

/// Verifies `bytes` as a `Request` and decodes it.
pub fn decode(bytes: &[u8]) -> Result<Request<'_>, DecodeError> {
    request(wire::root_as_request(bytes)?)
}

/// The request `message` holds. A `MATCH` has its attributes by name first,
/// then those by id.
fn request(message: wire::Request<'_>) -> Result<Request<'_>, DecodeError> {
    if let Some(insert) = message.command_as_insert() {
        let epoch = insert.epoch();
        Ok(Request::Insert {
            expr: expr(insert.expr(), epoch.is_some())?,
            document: document(insert.document())?,
            epoch,
        })
    } else if let Some(m) = message.command_as_match() {
        let (names, ids) = (m.attributes(), m.id_attributes());
        let epoch = m.epoch();
        if ids.is_some_and(|ids| !ids.is_empty()) && epoch.is_none() {
            return Err(DecodeError::NoEpoch);
        }
        // A loop rather than `collect`, as in `term`: a chain of the two
        // vectors would pull each attribute through the chain's `next`.
        let mut assignment =
            Vec::with_capacity(names.len() + ids.map_or(0, |ids| ids.len()));
        for f in names {
            assignment.push(KeyValue {
                key: FieldRef::Name(f.key()),
                value: value(f)?,
            });
        }
        for f in ids.into_iter().flatten() {
            let name = || format!("#{}", f.id());
            assignment.push(KeyValue {
                key: FieldRef::Id(FieldId::new(f.id())),
                value: value_of(
                    f.int(),
                    f.string(),
                    f.bool(),
                    f.decimal().map(|d| (d.digits(), d.places())),
                    name,
                )?,
            });
        }
        Ok(Request::Match { assignment, epoch })
    } else if let Some(describe) = message.command_as_describe() {
        Ok(Request::Describe {
            space: describe.space(),
            from: FieldId::new(describe.from()),
        })
    } else if message.command_type() == wire::Command::Hello {
        Err(DecodeError::UnexpectedHello)
    } else {
        Err(DecodeError::UnknownCommand)
    }
}

/// The expression `expr` encodes, built through [`ExprBuilder`], which
/// checks its shape. Its terms may be by id only if the `INSERT` has an
/// epoch, `has_epoch`.
fn expr(
    expr: wire::Expr<'_>,
    has_epoch: bool,
) -> Result<BooleanExpr<FieldRef<String>>, DecodeError> {
    let ops = expr.ops();
    let terms = expr.terms();
    let term_ops = ops.iter().filter(|op| op.kind() == wire::OpKind::Term);
    let (ops_count, terms_count) =
        (term_ops.count(), terms.map_or(0, |t| t.len()));
    if ops_count != terms_count {
        return Err(DecodeError::TermCount {
            ops: ops_count,
            terms: terms_count,
        });
    }

    let mut terms = terms.into_iter().flatten().enumerate();
    let mut builder = ExprBuilder::new();
    for (at, op) in ops.iter().enumerate() {
        match op.kind() {
            wire::OpKind::Term => {
                // The counts match, so there is a next term.
                let (i, t) = terms.next().expect("one term per Term op");
                let key = match (t.key(), t.id()) {
                    (Some(name), None) => FieldRef::Name(name.to_string()),
                    (None, Some(_)) if !has_epoch => {
                        return Err(DecodeError::NoEpoch);
                    }
                    (None, Some(id)) => FieldRef::Id(FieldId::new(id)),
                    _ => return Err(DecodeError::TermKey { at: i }),
                };
                builder.term(term(key, t)?);
            }
            wire::OpKind::Not => builder.not()?,
            wire::OpKind::And => builder.and(op.arity())?,
            wire::OpKind::Or => builder.or(op.arity())?,
            kind => return Err(DecodeError::UnknownOp { at, kind: kind.0 }),
        }
    }
    Ok(builder.finish()?)
}

/// `t`, on the field `key`.
fn term(
    key: FieldRef<String>,
    t: wire::Term<'_>,
) -> Result<Term<FieldRef<String>>, DecodeError> {
    // Sized once, then `extend`ed from the chain rather than `collect`ed:
    // `collect` pulls each value through the three-way chain's `next`, which
    // isn't inlined, and that call per value was half of #84's +3.3% on
    // `server_insert`. `extend` lets the chain push its values in one loop
    // per source.
    let (ints, strings, bools) = (t.ints(), t.strings(), t.bools());

    let mut values = Vec::with_capacity(
        ints.map_or(0, |v| v.len())
            + strings.map_or(0, |v| v.len())
            + bools.map_or(0, |v| v.len()),
    );
    let extent = ints
        .into_iter()
        .flatten()
        .map(Value::from)
        .chain(strings.into_iter().flatten().map(Value::from))
        .chain(bools.into_iter().flatten().map(Value::from));

    values.extend(extent);
    for d in t.decimals().into_iter().flatten() {
        values.push(Value::Decimal(decode_decimal(d.digits(), d.places())?));
    }

    // A loop rather than `extend`, which can't stop at an empty range: a `?`
    // in its closure would return from the closure, not from `term`.
    let wire_ranges = t.ranges();
    let mut ranges = Vec::with_capacity(wire_ranges.map_or(0, |r| r.len()));
    let forms = t.range_forms();
    let count = wire_ranges.map_or(0, |r| r.len());
    if let Some(forms) = forms
        && forms.len() != count
    {
        return Err(DecodeError::RangeForms {
            forms: forms.len(),
            ranges: count,
        });
    }
    for (i, r) in wire_ranges.into_iter().flatten().enumerate() {
        let (lo, hi) = (r.lo(), r.hi());
        let range =
            Interval::new(lo, hi).ok_or(DecodeError::EmptyRange { lo, hi })?;
        let Some(form) = forms.map(|f| f.get(i)) else {
            ranges.push(range);
            continue;
        };
        let (open_lo, open_hi) = match form.open() {
            wire::RangeOpen::Closed => (false, false),
            wire::RangeOpen::OpenLo => (true, false),
            wire::RangeOpen::OpenHi => (false, true),
            other => return Err(DecodeError::UnknownRangeOpen(other.0)),
        };
        let scale = match form.places() {
            0 => Scale::Integer { open_lo, open_hi },
            p if p <= MAX_PLACES => Scale::Decimal {
                places: p,
                open_lo,
                open_hi,
            },
            p => {
                return Err(DecodeError::BadDecimal {
                    digits: lo,
                    places: p,
                });
            }
        };
        ranges.push(range.with_scale(scale));
    }

    Ok(Term {
        key,
        negated: t.negated(),
        values,
        ranges,
    })
}

fn document(doc: wire::Document<'_>) -> Result<Document, DecodeError> {
    let attributes = doc
        .attributes()
        .into_iter()
        .flatten()
        .map(|f| Ok((f.key().to_string(), value(f)?.to_owned())))
        .collect::<Result<_, DecodeError>>()?;
    Ok(Document::new(attributes)?)
}

/// `attribute`'s value, borrowed from the message.
fn value<'a>(
    attribute: wire::Attribute<'a>,
) -> Result<ValueRef<'a>, DecodeError> {
    value_of(
        attribute.int(),
        attribute.string(),
        attribute.bool(),
        attribute.decimal().map(|d| (d.digits(), d.places())),
        || attribute.key().to_string(),
    )
}

/// The decimal of `digits` at `places`, if there is one.
fn decode_decimal(digits: i64, places: u8) -> Result<Decimal, DecodeError> {
    Decimal::new(digits, places)
        .or_else(|| (places == 0).then(|| Decimal::from_integer(digits)))
        .ok_or(DecodeError::BadDecimal { digits, places })
}

/// The value an attribute's `int`, `string`, `bool` and `decimal` hold:
/// exactly one of them. `name` names the attribute for an error.
fn value_of<'a>(
    int: Option<i64>,
    string: Option<&'a str>,
    bool: Option<bool>,
    decimal: Option<(i64, u8)>,
    name: impl FnOnce() -> String,
) -> Result<ValueRef<'a>, DecodeError> {
    match (int, string, bool, decimal) {
        (Some(i), None, None, None) => Ok(ValueRef::Integer(i)),
        (None, Some(s), None, None) => Ok(ValueRef::String(s)),
        (None, None, Some(b), None) => Ok(ValueRef::Boolean(b)),
        (None, None, None, Some((digits, places))) => {
            Ok(ValueRef::Decimal(decode_decimal(digits, places)?))
        }
        (None, None, None, None) => Err(DecodeError::NoValue(name())),
        _ => Err(DecodeError::TwoValues(name())),
    }
}

#[cfg(test)]
mod tests {
    use flatbuffers::FlatBufferBuilder;

    use super::*;
    use crate::core::commands::grammar::CommandParser;
    use crate::core::expr::normalize::MAX_DEPTH;
    use crate::core::wire::{
        AttributeArgs, DocumentArgs, ExprArgs, InsertArgs, Op, OpKind,
        RequestArgs, TermArgs,
    };

    /// An `INSERT` whose expression is `ops` over `terms` terms `a ∈ {i}`,
    /// the first also holding `range`, with a document of `attributes`; a
    /// attribute of `None` has no value.
    fn encode(
        ops: &[Op],
        terms: usize,
        range: Option<(i64, i64)>,
        attributes: &[(&str, Option<i64>)],
    ) -> Vec<u8> {
        let mut b = FlatBufferBuilder::new();
        let terms: Vec<_> = (0..terms)
            .map(|i| {
                let key = b.create_string("a");
                let ints = b.create_vector(&[i as i64]);
                let ranges = range.filter(|_| i == 0).map(|(lo, hi)| {
                    b.create_vector(&[wire::Interval::new(lo, hi)])
                });
                wire::Term::create(
                    &mut b,
                    &TermArgs {
                        key: Some(key),
                        ints: Some(ints),
                        ranges,
                        ..Default::default()
                    },
                )
            })
            .collect();
        let terms = b.create_vector(&terms);
        let ops = b.create_vector(ops);
        let expr = wire::Expr::create(
            &mut b,
            &ExprArgs {
                ops: Some(ops),
                terms: Some(terms),
            },
        );
        let attributes: Vec<_> = attributes
            .iter()
            .map(|&(key, value)| {
                let key = b.create_string(key);
                wire::Attribute::create(
                    &mut b,
                    &AttributeArgs {
                        key: Some(key),
                        int: value,
                        string: None,
                        bool: None,
                        decimal: None,
                    },
                )
            })
            .collect();
        let attributes = b.create_vector(&attributes);
        let document = wire::Document::create(
            &mut b,
            &DocumentArgs {
                attributes: Some(attributes),
            },
        );
        let insert = wire::Insert::create(
            &mut b,
            &InsertArgs {
                expr: Some(expr),
                document: Some(document),
                epoch: None,
            },
        );
        let request = wire::Request::create(
            &mut b,
            &RequestArgs {
                command_type: wire::Command::Insert,
                command: Some(insert.as_union_value()),
            },
        );
        wire::finish_request_buffer(&mut b, request);
        b.finished_data().to_vec()
    }

    fn term() -> Op {
        Op::new(OpKind::Term, 0)
    }

    /// `ops` over that many terms, with a valid document.
    fn decode_ops(ops: &[Op]) -> Result<(), DecodeError> {
        let terms = ops.iter().filter(|op| op.kind() == OpKind::Term).count();
        decode(&encode(ops, terms, None, &[("id", Some(1))])).map(drop)
    }

    /// An `INSERT` encoded by a client decodes to the command the grammar
    /// parses from the same text.
    #[test]
    fn decodes_what_the_text_describes() {
        let text = "INSERT city IN {'NYC', 'ATL'} AND (age > 20 OR NOT age = 3) \
                    MATCHING {id=8, name='x'}";
        let mut b = FlatBufferBuilder::new();
        assert_eq!(
            decode(super::super::tests::insert(&mut b)),
            Ok(CommandParser::new().parse_str(text).unwrap().into())
        );
    }

    #[test]
    fn an_operator_missing_operands_is_an_error() {
        let ops = [term(), Op::new(OpKind::And, 2)];
        assert_eq!(
            decode_ops(&ops),
            Err(ExprError::MissingOperands { at: 1 }.into())
        );
        assert_eq!(
            decode_ops(&[Op::new(OpKind::Not, 0)]),
            Err(ExprError::MissingOperands { at: 0 }.into())
        );
    }

    #[test]
    fn an_operator_joining_nothing_is_an_error() {
        let ops = [term(), Op::new(OpKind::Or, 0)];
        assert_eq!(
            decode_ops(&ops),
            Err(ExprError::NoOperands { at: 1 }.into())
        );
    }

    #[test]
    fn ops_must_make_one_expression() {
        assert_eq!(
            decode_ops(&[term(), term()]),
            Err(ExprError::NotOneExpression { subtrees: 2 }.into())
        );
        assert_eq!(
            decode_ops(&[]),
            Err(ExprError::NotOneExpression { subtrees: 0 }.into())
        );
    }

    #[test]
    fn each_term_op_needs_a_term() {
        let bytes = encode(&[term()], 2, None, &[("id", Some(1))]);
        assert_eq!(
            decode(&bytes),
            Err(DecodeError::TermCount { ops: 1, terms: 2 })
        );
    }

    #[test]
    fn an_unknown_op_is_an_error() {
        let ops = [term(), Op::new(OpKind(9), 0)];
        assert_eq!(
            decode_ops(&ops),
            Err(DecodeError::UnknownOp { at: 1, kind: 9 })
        );
    }

    /// `((a AND a) AND a) …`, `levels` ANDs deep.
    fn nested_ands(levels: usize) -> Vec<Op> {
        let mut ops = vec![term()];
        for _ in 0..levels {
            ops.extend([term(), Op::new(OpKind::And, 2)]);
        }
        ops
    }

    #[test]
    fn nesting_is_limited() {
        assert!(decode_ops(&nested_ands(MAX_DEPTH - 1)).is_ok());
        assert_eq!(
            decode_ops(&nested_ands(MAX_DEPTH)),
            Err(ExprError::TooDeep { limit: MAX_DEPTH }.into())
        );
    }

    #[test]
    fn an_empty_range_is_an_error() {
        let bytes = encode(&[term()], 1, Some((5, 3)), &[("id", Some(1))]);
        assert_eq!(
            decode(&bytes),
            Err(DecodeError::EmptyRange { lo: 5, hi: 3 })
        );
    }

    #[test]
    fn document_attributes_need_a_value_and_a_unique_key() {
        let bytes = encode(&[term()], 1, None, &[("id", None)]);
        assert_eq!(decode(&bytes), Err(DecodeError::NoValue("id".into())));
        let bytes =
            encode(&[term()], 1, None, &[("id", Some(1)), ("id", Some(2))]);
        assert_eq!(decode(&bytes), Err(DuplicateAttribute("id".into()).into()));
    }

    #[test]
    fn a_attribute_with_two_values_is_an_error() {
        let mut b = FlatBufferBuilder::new();
        let key = Some(b.create_string("a"));
        let string = Some(b.create_string("x"));
        let attribute = wire::Attribute::create(
            &mut b,
            &AttributeArgs {
                key,
                int: Some(1),
                string,
                bool: None,
                decimal: None,
            },
        );
        let attributes = Some(b.create_vector(&[attribute]));
        let m = wire::Match::create(
            &mut b,
            &wire::MatchArgs {
                attributes,
                ..Default::default()
            },
        );
        let request = wire::Request::create(
            &mut b,
            &RequestArgs {
                command_type: wire::Command::Match,
                command: Some(m.as_union_value()),
            },
        );
        wire::finish_request_buffer(&mut b, request);
        assert_eq!(
            decode(b.finished_data()),
            Err(DecodeError::TwoValues("a".into()))
        );
    }

    /// Ids mean something only in one epoch of a space.
    #[test]
    fn attributes_by_id_without_an_epoch_are_an_error() {
        let bytes = crate::core::wire::encode(&Request::Match {
            assignment: vec![KeyValue::new(FieldRef::Id(FieldId::new(0)), 1)],
            epoch: None,
        });
        assert_eq!(decode(&bytes), Err(DecodeError::NoEpoch));
    }

    /// The same for an `INSERT`'s terms.
    #[test]
    fn terms_by_id_without_an_epoch_are_an_error() {
        let mut builder = ExprBuilder::new();
        builder.term(Term {
            key: FieldRef::Id(FieldId::new(0)),
            negated: false,
            values: vec![Value::Integer(1)],
            ranges: Vec::new(),
        });
        let bytes = crate::core::wire::encode(&Request::Insert {
            expr: builder.finish().unwrap(),
            document: Document::new(Vec::new()).unwrap(),
            epoch: None,
        });
        assert_eq!(decode(&bytes), Err(DecodeError::NoEpoch));
    }

    /// An `INSERT` of one term `a = 1`, keyed by `key` and `id`.
    fn insert_keyed(key: Option<&str>, id: Option<u32>) -> Vec<u8> {
        let mut b = FlatBufferBuilder::new();
        let key = key.map(|k| b.create_string(k));
        let ints = Some(b.create_vector(&[1i64]));
        let term = wire::Term::create(
            &mut b,
            &TermArgs {
                key,
                id,
                ints,
                ..Default::default()
            },
        );
        let terms = Some(b.create_vector(&[term]));
        let ops = Some(b.create_vector(&[Op::new(OpKind::Term, 0)]));
        let expr = wire::Expr::create(&mut b, &ExprArgs { ops, terms });
        let document = wire::Document::create(&mut b, &DocumentArgs::default());
        let insert = wire::Insert::create(
            &mut b,
            &InsertArgs {
                expr: Some(expr),
                document: Some(document),
                epoch: Some(1),
            },
        );
        let request = wire::Request::create(
            &mut b,
            &RequestArgs {
                command_type: wire::Command::Insert,
                command: Some(insert.as_union_value()),
            },
        );
        wire::finish_request_buffer(&mut b, request);
        b.finished_data().to_vec()
    }

    /// A term's field is a name or an id, never neither or both.
    #[test]
    fn a_term_needs_a_key_or_an_id() {
        assert!(decode(&insert_keyed(Some("a"), None)).is_ok());
        assert!(decode(&insert_keyed(None, Some(0))).is_ok());
        let bad = Err(DecodeError::TermKey { at: 0 });
        assert_eq!(decode(&insert_keyed(None, None)), bad);
        assert_eq!(decode(&insert_keyed(Some("a"), Some(0))), bad);
    }

    #[test]
    fn a_request_without_a_command_is_an_error() {
        let mut b = FlatBufferBuilder::new();
        let request = wire::Request::create(&mut b, &RequestArgs::default());
        wire::finish_request_buffer(&mut b, request);
        assert_eq!(decode(b.finished_data()), Err(DecodeError::UnknownCommand));
    }

    #[test]
    fn a_truncated_message_is_an_error() {
        let bytes = encode(&[term()], 1, None, &[("id", Some(1))]);
        assert!(matches!(
            decode(&bytes[..bytes.len() - 8]),
            Err(DecodeError::Invalid(_))
        ));
    }
}
