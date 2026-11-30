//! Requests to their wire form: a [`Request`] to the
//! [`wire::Request`](super::Request) message a client sends.
//! [`decode`](super::decode()) reads it back as the same request.

use flatbuffers::{FlatBufferBuilder, WIPOffset};

use crate::core::decimal::Decimal;
use crate::core::document::Document;
use crate::core::expr::ast::{BooleanExpr, Op};
use crate::core::request::{FieldRef, Request};
use crate::core::schema::FieldId;
use crate::core::term::{Scale, Term};
use crate::core::value::ValueRef;
use crate::core::wire;

/// `request` as a `Request` message.
pub fn encode(request: &Request<'_>) -> Vec<u8> {
    let mut fbb = FlatBufferBuilder::new();
    let (command_type, command) = match request {
        Request::Insert {
            expr,
            document,
            epoch,
        } => {
            let expr = encode_expr(&mut fbb, expr);
            let document = encode_document(&mut fbb, document);
            let insert = wire::Insert::create(
                &mut fbb,
                &wire::InsertArgs {
                    expr: Some(expr),
                    document: Some(document),
                    epoch: *epoch,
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
    expr: &BooleanExpr<FieldRef<String>>,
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

/// Writes `term`, its field by name or by id, with its values split by type
/// as the schema stores them. Empty vectors are left out.
fn encode_term<'fbb>(
    fbb: &mut FlatBufferBuilder<'fbb>,
    term: &Term<FieldRef<String>>,
) -> WIPOffset<wire::Term<'fbb>> {
    let (key, id) = match &term.key {
        FieldRef::Name(name) => (Some(fbb.create_string(name)), None),
        FieldRef::Id(id) => (None, Some(id.get())),
    };
    let ints: Vec<i64> = term
        .values
        .iter()
        .filter_map(|v| match v.as_ref() {
            ValueRef::Integer(i) => Some(i),
            _ => None,
        })
        .collect();
    let strings: Vec<_> = term
        .values
        .iter()
        .filter_map(|v| match v.as_ref() {
            ValueRef::String(s) => Some(fbb.create_string(s)),
            _ => None,
        })
        .collect();
    let bools: Vec<bool> = term
        .values
        .iter()
        .filter_map(|v| match v.as_ref() {
            ValueRef::Boolean(b) => Some(b),
            _ => None,
        })
        .collect();
    let decimals: Vec<wire::Decimal> = term
        .values
        .iter()
        .filter_map(|v| match v.as_ref() {
            ValueRef::Decimal(d) => Some(wire_decimal(d)),
            _ => None,
        })
        .collect();
    let ranges: Vec<_> = term
        .ranges
        .iter()
        .map(|r| wire::Interval::new(r.lo(), r.hi()))
        .collect();
    let forms: Vec<_> =
        term.ranges.iter().map(|r| range_form(r.scale())).collect();
    let closed_integers = forms
        .iter()
        .all(|f| f.open() == wire::RangeOpen::Closed && f.places() == 0);
    let ints = (!ints.is_empty()).then(|| fbb.create_vector(&ints));
    let strings = (!strings.is_empty()).then(|| fbb.create_vector(&strings));
    let ranges = (!ranges.is_empty()).then(|| fbb.create_vector(&ranges));
    let bools = (!bools.is_empty()).then(|| fbb.create_vector(&bools));
    let decimals = (!decimals.is_empty()).then(|| fbb.create_vector(&decimals));
    let range_forms = (!closed_integers).then(|| fbb.create_vector(&forms));
    wire::Term::create(
        fbb,
        &wire::TermArgs {
            key,
            negated: term.negated,
            ints,
            strings,
            ranges,
            bools,
            id,
            decimals,
            range_forms,
        },
    )
}

/// How a range was written, as the wire says it: its open end, if any,
/// and its places, 0 for integers. Only a range parsed from text has an
/// open end, and none has both.
fn range_form(scale: Scale) -> wire::RangeForm {
    let (places, open_lo, open_hi) = match scale {
        Scale::Integer { open_lo, open_hi } => (0, open_lo, open_hi),
        Scale::Decimal {
            places,
            open_lo,
            open_hi,
        } => (places, open_lo, open_hi),
    };
    let open = match (open_lo, open_hi) {
        (true, _) => wire::RangeOpen::OpenLo,
        (_, true) => wire::RangeOpen::OpenHi,
        _ => wire::RangeOpen::Closed,
    };
    wire::RangeForm::new(open, places)
}

/// A decimal as the wire holds it.
fn wire_decimal(d: Decimal) -> wire::Decimal {
    wire::Decimal::new(d.digits(), d.places())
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
        ValueRef::Decimal(d) => wire::AttributeArgs {
            key,
            decimal: Some(&wire_decimal(d)),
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
            ..Default::default()
        },
        ValueRef::String(s) => wire::IdAttributeArgs {
            id,
            string: Some(fbb.create_string(s)),
            ..Default::default()
        },
        ValueRef::Boolean(b) => wire::IdAttributeArgs {
            id,
            bool: Some(b),
            ..Default::default()
        },
        ValueRef::Decimal(d) => wire::IdAttributeArgs {
            id,
            decimal: Some(&wire_decimal(d)),
            ..Default::default()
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

    /// Decoding what `encode` writes gives back the parsed command, down to
    /// each decimal's places, which its equality ignores (`12.5 == 12.50`)
    /// but its `Debug` shows.
    fn assert_round_trips(text: &str) {
        let request = parse(text);
        let bytes = encode(&request);
        let decoded = decode(&bytes);
        assert_eq!(
            format!("{decoded:?}"),
            format!("{:?}", Ok::<_, ()>(&request)),
            "{text}"
        );
        assert_eq!(decoded, Ok(request), "{text}");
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
            // Decimals, and how each range was written: open ends,
            // decimal bounds at their places, closed integers.
            "INSERT price IN {12.5, -0.25, 10} AND price < 9 AND price >= 1 \
             AND (price > 0.5 OR price BETWEEN -1.25 AND 3) \
             MATCHING {id=3, price=12.50, rate=-0.000001}",
            // Places as written, past 6 and up to 18.
            "INSERT price IN {12.500, 0.000000001} AND price < 1.005 \
             AND price >= -0.000000000000000001 \
             MATCHING {p=12.500, q=99999999999999999.9}",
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
            "MATCH {price=12.5, price=-0.25, price=10}",
            "MATCH {price=12.50, price=0.000000001}",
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

    /// `text`'s `INSERT` as a caching client that knows `known` sends it:
    /// the terms on those fields by id, their ids their indexes there.
    fn insert_by_id(text: &str, known: &[&str]) -> Request<'static> {
        let command = CommandParser::new().parse_str(text).unwrap();
        let Request::Insert { expr, document, .. } = command.into() else {
            panic!("not an insert: {text}");
        };
        let expr = expr.map_keys(|key| match key {
            FieldRef::Name(name) => match known.iter().position(|&k| k == name)
            {
                Some(id) => FieldRef::Id(FieldId::new(id as u32)),
                None => FieldRef::Name(name),
            },
            key => key,
        });
        Request::Insert {
            expr,
            document,
            epoch: Some(7),
        }
    }

    /// A caching client's `INSERT`: some terms by name, some by id, in the
    /// order written.
    #[test]
    fn inserts_by_id_round_trip() {
        let request = insert_by_id(
            "INSERT city IN {'NYC', 'ATL'} AND (age > 20 OR NOT zone = 3) \
             MATCHING {id=8, name='x'}",
            &["age", "city"],
        );
        assert_eq!(decode(&encode(&request)), Ok(request));
    }

    /// Terms by id make an `INSERT` on fields the client knows smaller: each
    /// term's id is in place of the offset to its name, so it saves the
    /// name's string (its length, bytes and padding, 8 bytes for `age`), for
    /// 8 bytes of epoch once. 416 bytes by name, 392 by id here; one term
    /// on a short name is 8 bytes larger by id.
    #[test]
    fn an_insert_by_id_is_smaller() {
        let text = "INSERT city IN {'NYC', 'ATL'} AND (age > 20 OR NOT age = 3) \
                    AND zone = 9 MATCHING {id=8}";
        let by_name = encode(&parse(text)).len();
        let by_id = encode(&insert_by_id(text, &["city", "age", "zone"])).len();
        assert!(by_id < by_name, "{by_id} B by id, {by_name} B by name");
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
