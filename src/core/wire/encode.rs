//! Requests to their wire form: a [`Request`] to the
//! [`wire::Request`](super::Request) message a client sends.
//! [`decode`](super::decode()) reads it back as the same request.

use flatbuffers::{FlatBufferBuilder, WIPOffset};

use crate::core::document::Document;
use crate::core::expr::ast::{BooleanExpr, Op};
use crate::core::request::{FieldRef, Request};
use crate::core::schema::FieldId;
use crate::core::term::Term;
use crate::core::value::ValueRef;
use crate::core::wire;

/// `request` as a `Request` message.
pub fn encode(request: &Request<'_>) -> Vec<u8> {
    let mut fbb = FlatBufferBuilder::new();
    let (command_type, command) = match request {
        Request::Insert { expr, document } => {
            let expr = encode_expr(&mut fbb, expr);
            let document = encode_document(&mut fbb, document);
            let insert = wire::Insert::create(
                &mut fbb,
                &wire::InsertArgs {
                    expr: Some(expr),
                    document: Some(document),
                },
            );
            (wire::Command::Insert, insert.as_union_value())
        }
        Request::Match { assignment, epoch } => {
            // The message keeps attributes by name and by id in two vectors.
            let mut names = Vec::with_capacity(assignment.len());
            let mut ids = Vec::new();
            for kv in assignment {
                match kv.key {
                    FieldRef::Name(name) => {
                        names.push(encode_attribute(&mut fbb, name, kv.value));
                    }
                    FieldRef::Id(id) => {
                        ids.push(encode_id_attribute(&mut fbb, id, kv.value));
                    }
                }
            }
            let attributes = Some(fbb.create_vector(&names));
            let id_attributes =
                (!ids.is_empty()).then(|| fbb.create_vector(&ids));
            let m = wire::Match::create(
                &mut fbb,
                &wire::MatchArgs {
                    attributes,
                    id_attributes,
                    epoch: *epoch,
                },
            );
            (wire::Command::Match, m.as_union_value())
        }
        Request::Describe { space, from } => {
            let space = space.map(|s| fbb.create_string(s));
            let describe = wire::Describe::create(
                &mut fbb,
                &wire::DescribeArgs {
                    space,
                    from: from.get(),
                },
            );
            (wire::Command::Describe, describe.as_union_value())
        }
    };
    let request = wire::Request::create(
        &mut fbb,
        &wire::RequestArgs {
            command_type,
            command: Some(command),
        },
    );
    wire::finish_request_buffer(&mut fbb, request);
    fbb.finished_data().to_vec()
}

/// `expr`'s ops as they're stored, with each term written in turn.
fn encode_expr<'fbb>(
    fbb: &mut FlatBufferBuilder<'fbb>,
    expr: &BooleanExpr<String>,
) -> WIPOffset<wire::Expr<'fbb>> {
    let mut terms = Vec::new();
    let ops: Vec<_> = expr
        .ops()
        .iter()
        .map(|op| match op {
            Op::Term(term) => {
                terms.push(encode_term(fbb, term));
                wire::Op::new(wire::OpKind::Term, 0)
            }
            Op::Not => wire::Op::new(wire::OpKind::Not, 0),
            Op::And(n) => wire::Op::new(wire::OpKind::And, *n),
            Op::Or(n) => wire::Op::new(wire::OpKind::Or, *n),
        })
        .collect();
    let ops = fbb.create_vector(&ops);
    let terms = fbb.create_vector(&terms);
    wire::Expr::create(
        fbb,
        &wire::ExprArgs {
            ops: Some(ops),
            terms: Some(terms),
        },
    )
}

/// Writes `term`, with its values split by type as the schema stores them.
/// Empty vectors are left out.
fn encode_term<'fbb>(
    fbb: &mut FlatBufferBuilder<'fbb>,
    term: &Term,
) -> WIPOffset<wire::Term<'fbb>> {
    let key = fbb.create_string(&term.key);
    let ints: Vec<i64> = term
        .values
        .iter()
        .filter_map(|v| match v.as_ref() {
            ValueRef::Integer(i) => Some(i),
            ValueRef::String(_) | ValueRef::Boolean(_) => None,
        })
        .collect();
    let strings: Vec<_> = term
        .values
        .iter()
        .filter_map(|v| match v.as_ref() {
            ValueRef::String(s) => Some(fbb.create_string(s)),
            ValueRef::Integer(_) | ValueRef::Boolean(_) => None,
        })
        .collect();
    let bools: Vec<bool> = term
        .values
        .iter()
        .filter_map(|v| match v.as_ref() {
            ValueRef::Boolean(b) => Some(b),
            ValueRef::Integer(_) | ValueRef::String(_) => None,
        })
        .collect();
    let ranges: Vec<_> = term
        .ranges
        .iter()
        .map(|r| wire::Interval::new(r.lo(), r.hi()))
        .collect();
    let ints = (!ints.is_empty()).then(|| fbb.create_vector(&ints));
    let strings = (!strings.is_empty()).then(|| fbb.create_vector(&strings));
    let ranges = (!ranges.is_empty()).then(|| fbb.create_vector(&ranges));
    let bools = (!bools.is_empty()).then(|| fbb.create_vector(&bools));
    wire::Term::create(
        fbb,
        &wire::TermArgs {
            key: Some(key),
            negated: term.negated,
            ints,
            strings,
            ranges,
            bools,
        },
    )
}

/// Writes `document`, for a request's `INSERT` or a response's `MATCH`.
pub fn encode_document<'fbb>(
    fbb: &mut FlatBufferBuilder<'fbb>,
    document: &Document,
) -> WIPOffset<wire::Document<'fbb>> {
    let attributes: Vec<_> = document
        .attributes()
        .map(|(key, value)| encode_attribute(fbb, key, value.as_ref()))
        .collect();
    let attributes = Some(fbb.create_vector(&attributes));
    wire::Document::create(fbb, &wire::DocumentArgs { attributes })
}

fn encode_attribute<'fbb>(
    fbb: &mut FlatBufferBuilder<'fbb>,
    key: &str,
    value: ValueRef<'_>,
) -> WIPOffset<wire::Attribute<'fbb>> {
    let key = Some(fbb.create_string(key));
    let args = match value {
        ValueRef::Integer(i) => wire::AttributeArgs {
            key,
            int: Some(i),
            ..Default::default()
        },
        ValueRef::String(s) => wire::AttributeArgs {
            key,
            string: Some(fbb.create_string(s)),
            ..Default::default()
        },
        ValueRef::Boolean(b) => wire::AttributeArgs {
            key,
            bool: Some(b),
            ..Default::default()
        },
    };
    wire::Attribute::create(fbb, &args)
}

fn encode_id_attribute<'fbb>(
    fbb: &mut FlatBufferBuilder<'fbb>,
    id: FieldId,
    value: ValueRef<'_>,
) -> WIPOffset<wire::IdAttribute<'fbb>> {
    let id = id.get();
    let args = match value {
        ValueRef::Integer(i) => wire::IdAttributeArgs {
            id,
            int: Some(i),
            string: None,
            bool: None,
        },
        ValueRef::String(s) => wire::IdAttributeArgs {
            id,
            int: None,
            string: Some(fbb.create_string(s)),
            bool: None,
        },
        ValueRef::Boolean(b) => wire::IdAttributeArgs {
            id,
            int: None,
            string: None,
            bool: Some(b),
        },
    };
    wire::IdAttribute::create(fbb, &args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::assignment::KeyValue;
    use crate::core::commands::grammar::CommandParser;
    use crate::core::wire::decode;

    /// `text`'s command, as text sends it.
    fn parse(text: &str) -> Request<'_> {
        CommandParser::new().parse_str(text).unwrap().into()
    }

    /// Decoding what `encode` writes gives back the parsed command.
    fn assert_round_trips(text: &str) {
        let request = parse(text);
        assert_eq!(decode(&encode(&request)), Ok(request), "{text}");
    }

    #[test]
    fn inserts_round_trip() {
        for text in [
            "INSERT a = 1 MATCHING {id=1}",
            "INSERT city IN {'NYC', 'ATL'} AND (age > 20 OR NOT age = 3) \
             MATCHING {id=8, name='x'}",
            "INSERT NOT (a != 'x' OR b NOT IN {1, -2}) AND c <= -5 \
             MATCHING {id=-1, s='MATCHING'}",
            "INSERT a > 1 OR a < -1 OR NOT NOT b = 'y' MATCHING {}",
            "INSERT done AND NOT late OR flag IN {TRUE, FALSE} \
             MATCHING {id=2, ok=TRUE, gone=FALSE}",
        ] {
            assert_round_trips(text);
        }
    }

    #[test]
    fn matches_round_trip() {
        for text in [
            "MATCH {}",
            "MATCH {a=1}",
            "MATCH {city='NYC', age=-25, tag='a', tag='b', tag=3}",
            "MATCH {done=TRUE, late=FALSE}",
        ] {
            assert_round_trips(text);
        }
    }

    #[test]
    fn describes_round_trip() {
        assert_round_trips("DESCRIBE");
        assert_round_trips("DESCRIBE people");
        // Text always asks from 0; a caching client asks from later.
        let request = Request::Describe {
            space: Some("people"),
            from: FieldId::new(3),
        };
        assert_eq!(decode(&encode(&request)), Ok(request));
    }

    /// A caching client's `MATCH`: some attributes by name, some by id. The
    /// message keeps the two apart, so they decode names first.
    #[test]
    fn matches_by_id_round_trip() {
        let request = Request::Match {
            assignment: vec![
                KeyValue::new(FieldRef::Name("zone"), 9),
                KeyValue::new(FieldRef::Id(FieldId::new(1)), 3),
                KeyValue::new(FieldRef::Id(FieldId::new(0)), "NYC"),
                KeyValue::new(FieldRef::Id(FieldId::new(2)), true),
            ],
            epoch: Some(7),
        };
        assert_eq!(decode(&encode(&request)), Ok(request));
    }

    /// A decoded `MATCH` points into the message rather than copying it.
    #[test]
    fn a_match_borrows_from_the_message() {
        let bytes = encode(&parse("MATCH {city='NYC'}"));
        let Ok(Request::Match { assignment, .. }) = decode(&bytes) else {
            panic!("not a match");
        };
        let KeyValue {
            key: FieldRef::Name(key),
            value: ValueRef::String(city),
        } = assignment[0]
        else {
            panic!("not a string by name");
        };
        assert!(bytes.as_ptr_range().contains(&city.as_ptr()));
        assert!(bytes.as_ptr_range().contains(&key.as_ptr()));
    }
}
