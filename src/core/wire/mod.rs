//! The wire format: requests and responses as FlatBuffers, for clients in
//! any language.
//!
//! The types are generated from `schema/wire.fbs` into `generated.rs`,
//! which is committed, so building rump doesn't need `flatc`. They are
//! views: each reads its fields out of the message's bytes when asked,
//! without copying them. Read a request with [`root_as_request`] and a
//! response with [`root_as_response`]; both verify the message first.
//!
//! After changing the schema, regenerate with `scripts/generate-wire.sh`. It
//! needs the `flatc` that `.devcontainer/install-flatc.sh` installs, the same
//! version as the `flatbuffers` crate. CI runs it with `--check` and fails if
//! this file is out of date.

// Generated code is neither formatted nor linted: `flatc` owns its style.
#[rustfmt::skip]
#[allow(clippy::all)]
mod generated;

pub use generated::rump::wire::*;

mod decode;
mod encode;
pub mod frame;
pub mod handshake;

/// Where a server listens, and a client connects, unless told otherwise.
pub const DEFAULT_ADDR: &str = "127.0.0.1:5311";

pub use decode::{DecodeError, decode};
pub use encode::{encode, encode_document};

/// Verifies `buf` as a [`Response`] and reads it. The schema's root type is
/// [`Request`], so `flatc` generates this only for requests.
pub fn root_as_response(
    buf: &[u8],
) -> Result<Response<'_>, flatbuffers::InvalidFlatbuffer> {
    flatbuffers::root::<Response>(buf)
}

/// Finishes `fbb`'s message with `root` and the schema's identifier, as
/// [`finish_request_buffer`] does for a request.
pub fn finish_response_buffer<'a, A: flatbuffers::Allocator + 'a>(
    fbb: &mut flatbuffers::FlatBufferBuilder<'a, A>,
    root: flatbuffers::WIPOffset<Response<'a>>,
) {
    fbb.finish(root, Some(REQUEST_IDENTIFIER));
}

#[cfg(test)]
mod tests {
    use flatbuffers::FlatBufferBuilder;

    use super::*;

    /// `INSERT city IN {'NYC', 'ATL'} AND (age > 20 OR NOT age = 3)
    /// MATCHING {id=8, name='x'}`, encoded into `b` as a client would.
    pub(super) fn insert<'b>(b: &'b mut FlatBufferBuilder<'_>) -> &'b [u8] {
        let city = b.create_string("city");
        let nyc = b.create_string("NYC");
        let atl = b.create_string("ATL");
        let strings = b.create_vector(&[nyc, atl]);
        let city_in = Term::create(
            b,
            &TermArgs {
                key: Some(city),
                strings: Some(strings),
                ..Default::default()
            },
        );
        let age = b.create_string("age");
        let ranges = b.create_vector(&[Interval::new(21, i64::MAX)]);
        // `> 20`, so its low end is open.
        let forms = b.create_vector(&[RangeForm::new(RangeOpen::OpenLo, 0)]);
        let age_gt = Term::create(
            b,
            &TermArgs {
                key: Some(age),
                ranges: Some(ranges),
                range_forms: Some(forms),
                ..Default::default()
            },
        );
        let three = b.create_vector(&[3i64]);
        let age_eq = Term::create(
            b,
            &TermArgs {
                key: Some(age),
                ints: Some(three),
                ..Default::default()
            },
        );
        let terms = b.create_vector(&[city_in, age_gt, age_eq]);
        let ops = b.create_vector(&[
            Op::new(OpKind::Term, 0),
            Op::new(OpKind::Term, 0),
            Op::new(OpKind::Term, 0),
            Op::new(OpKind::Not, 0),
            Op::new(OpKind::Or, 2),
            Op::new(OpKind::And, 2),
        ]);
        let expr = Expr::create(
            b,
            &ExprArgs {
                ops: Some(ops),
                terms: Some(terms),
            },
        );

        let id = b.create_string("id");
        let id_attribute = Attribute::create(
            b,
            &AttributeArgs {
                key: Some(id),
                int: Some(8),
                string: None,
                bool: None,
                decimal: None,
            },
        );
        let name = b.create_string("name");
        let x = b.create_string("x");
        let name_attribute = Attribute::create(
            b,
            &AttributeArgs {
                key: Some(name),
                int: None,
                string: Some(x),
                bool: None,
                decimal: None,
            },
        );
        let attributes = b.create_vector(&[id_attribute, name_attribute]);
        let document = Document::create(
            b,
            &DocumentArgs {
                attributes: Some(attributes),
            },
        );

        let insert = Insert::create(
            b,
            &InsertArgs {
                expr: Some(expr),
                document: Some(document),
                epoch: None,
            },
        );
        let request = Request::create(
            b,
            &RequestArgs {
                command_type: Command::Insert,
                command: Some(insert.as_union_value()),
            },
        );
        finish_request_buffer(b, request);
        b.finished_data()
    }

    #[test]
    fn insert_reads_back_as_written() {
        let mut b = FlatBufferBuilder::new();
        let bytes = insert(&mut b);
        assert!(request_buffer_has_identifier(bytes));
        let request = root_as_request(bytes).unwrap();
        let insert = request.command_as_insert().unwrap();

        let expr = insert.expr();
        let kinds: Vec<_> = expr.ops().iter().map(|op| op.kind()).collect();
        assert_eq!(
            kinds,
            [
                OpKind::Term,
                OpKind::Term,
                OpKind::Term,
                OpKind::Not,
                OpKind::Or,
                OpKind::And
            ]
        );
        let terms = expr.terms().unwrap();
        assert_eq!(terms.len(), 3);
        let city = terms.get(0);
        assert_eq!(city.key(), Some("city"));
        let strings: Vec<_> = city.strings().unwrap().iter().collect();
        assert_eq!(strings, ["NYC", "ATL"]);
        let range = terms.get(1).ranges().unwrap().get(0);
        assert_eq!((range.lo(), range.hi()), (21, i64::MAX));
        let ints: Vec<_> = terms.get(2).ints().unwrap().iter().collect();
        assert_eq!(ints, [3]);

        let attributes = insert.document().attributes().unwrap();
        assert_eq!(attributes.get(0).key(), "id");
        assert_eq!(attributes.get(0).int(), Some(8));
        assert_eq!(attributes.get(1).string(), Some("x"));
    }

    #[test]
    fn a_truncated_message_is_rejected() {
        let mut b = FlatBufferBuilder::new();
        let bytes = insert(&mut b);
        assert!(root_as_request(&bytes[..bytes.len() - 8]).is_err());
    }
}
