//! Responses in their wire form: what the server sends back for each
//! request. A client reads one in place with
//! [`root_as_response`](crate::core::wire::root_as_response).
//!
//! Each function writes into a [`FlatBufferBuilder`] the connection keeps
//! and reuses, clearing it first, so a reply allocates only when it's
//! bigger than any before it.

use flatbuffers::{FlatBufferBuilder, UnionWIPOffset, WIPOffset};

use crate::core::expr::error::ExprError;
use crate::core::schema::{Described, Field, Type};
use crate::core::wire::{self, DecodeError, Reason};

use super::engine::Response;
use super::space::{ExecuteError, Space};

/// Writes the reply to a request that ran, as `result`, and returns it.
pub fn encode_reply<'b>(
    fbb: &'b mut FlatBufferBuilder<'_>,
    result: &Result<Response<'_>, ExecuteError>,
) -> &'b [u8] {
    match result {
        Ok(response) => encode_response(fbb, response),
        Err(error) => encode_failure(fbb, error.reason(), &error.to_string()),
    }
}

/// Writes a `Failed` reply, also for a request that didn't decode
/// ([`DecodeError::reason`]).
pub fn encode_failure<'b>(
    fbb: &'b mut FlatBufferBuilder<'_>,
    reason: Reason,
    message: &str,
) -> &'b [u8] {
    fbb.reset();
    let message = Some(fbb.create_string(message));
    let failed =
        wire::Failed::create(fbb, &wire::FailedArgs { reason, message });
    finish(fbb, wire::Reply::Failed, failed.as_union_value())
}

/// Writes the `Welcome` that opens a connection at protocol `version`, in a
/// session on `space`.
pub fn encode_welcome<'b>(
    fbb: &'b mut FlatBufferBuilder<'_>,
    version: u16,
    server: &str,
    space: &Space,
) -> &'b [u8] {
    fbb.reset();
    let server = Some(fbb.create_string(server));
    let epoch = space.epoch();
    let space = Some(fbb.create_string(&space.name));
    let welcome = wire::Welcome::create(
        fbb,
        &wire::WelcomeArgs {
            version,
            server,
            space,
            epoch,
        },
    );
    finish(fbb, wire::Reply::Welcome, welcome.as_union_value())
}

fn encode_response<'b>(
    fbb: &'b mut FlatBufferBuilder<'_>,
    response: &Response<'_>,
) -> &'b [u8] {
    fbb.reset();
    let (reply_type, reply) = match response {
        Response::Inserted { added } => {
            // Most `INSERT`s add nothing: leave the vector out.
            let added = (!added.is_empty()).then(|| encode_fields(fbb, added));
            let inserted =
                wire::Inserted::create(fbb, &wire::InsertedArgs { added });
            (wire::Reply::Inserted, inserted.as_union_value())
        }
        Response::Documents(documents) => {
            let documents: Vec<_> = documents
                .iter()
                .map(|d| wire::encode_document(fbb, d))
                .collect();
            let documents = Some(fbb.create_vector(&documents));
            let documents = wire::Documents::create(
                fbb,
                &wire::DocumentsArgs { documents },
            );
            (wire::Reply::Documents, documents.as_union_value())
        }
        Response::Schema(schema) => {
            let described = encode_schema(fbb, schema);
            (wire::Reply::Described, described.as_union_value())
        }
    };
    finish(fbb, reply_type, reply)
}

fn encode_schema<'fbb>(
    fbb: &mut FlatBufferBuilder<'fbb>,
    schema: &Described,
) -> WIPOffset<wire::Described<'fbb>> {
    let fields = Some(encode_fields(fbb, &schema.fields));
    wire::Described::create(
        fbb,
        &wire::DescribedArgs {
            fields,
            epoch: schema.epoch,
        },
    )
}

type Fields<'fbb> = WIPOffset<
    flatbuffers::Vector<'fbb, flatbuffers::ForwardsUOffset<wire::Field<'fbb>>>,
>;

fn encode_fields<'fbb>(
    fbb: &mut FlatBufferBuilder<'fbb>,
    fields: &[Field],
) -> Fields<'fbb> {
    let fields: Vec<_> = fields
        .iter()
        .map(|a| {
            let name = Some(fbb.create_string(&a.name));
            let kind = match a.ty {
                Type::String => wire::FieldType::String,
                Type::Integer => wire::FieldType::Integer,
                Type::Boolean => wire::FieldType::Boolean,
                Type::Decimal { .. } => wire::FieldType::Decimal,
            };
            wire::Field::create(
                fbb,
                &wire::FieldArgs {
                    name,
                    kind,
                    id: a.id.get(),
                    scale: a.ty.scale().unwrap_or(0),
                },
            )
        })
        .collect();
    fbb.create_vector(&fields)
}

fn finish<'b>(
    fbb: &'b mut FlatBufferBuilder<'_>,
    reply_type: wire::Reply,
    reply: WIPOffset<UnionWIPOffset>,
) -> &'b [u8] {
    let response = wire::Response::create(
        fbb,
        &wire::ResponseArgs {
            reply_type,
            reply: Some(reply),
        },
    );
    wire::finish_response_buffer(fbb, response);
    fbb.finished_data()
}

impl ExecuteError {
    /// Why the request failed, as a response gives it.
    pub fn reason(&self) -> Reason {
        match self {
            ExecuteError::Schema(_) => Reason::TypeMismatch,
            ExecuteError::Engine(_) => Reason::InvalidExpression,
            ExecuteError::NoSuchSpace(_) => Reason::NoSuchSpace,
            ExecuteError::NoSuchField(_) => Reason::NoSuchField,
            ExecuteError::StaleSchema => Reason::StaleSchema,
            ExecuteError::UnknownField(_) => Reason::UnknownField,
            ExecuteError::TooLargeForDecimal { .. } => Reason::OutOfRange,
            ExecuteError::TooPrecise { .. } => Reason::TooPrecise,
        }
    }
}

impl DecodeError {
    /// Why the request failed, as a response gives it. An expression nested
    /// too deep is the user's to fix, as it would be from text; any other
    /// failure is a client bug.
    pub fn reason(&self) -> Reason {
        match self {
            DecodeError::Expr(ExprError::TooDeep { .. }) => {
                Reason::InvalidExpression
            }
            _ => Reason::BadRequest,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::commands::grammar::CommandParser;
    use crate::core::wire::root_as_response;
    use crate::server::engine::DnfEngine;
    use crate::server::space::Space;

    /// Runs `text` in `space` and encodes the reply into `fbb`.
    fn reply(fbb: &mut FlatBufferBuilder<'_>, space: &Space, text: &str) {
        let command = CommandParser::new().parse_str(text).unwrap();
        encode_reply(fbb, &space.execute(command.into()));
    }

    /// Each field's name, type and id.
    fn fields<'a>(
        fields: flatbuffers::Vector<
            'a,
            flatbuffers::ForwardsUOffset<wire::Field<'a>>,
        >,
    ) -> Vec<(&'a str, wire::FieldType, u32)> {
        fields
            .iter()
            .map(|a| (a.name(), a.kind(), a.id()))
            .collect()
    }

    /// With the fields it added and their ids, and only those: none
    /// once the schema has them.
    #[test]
    fn an_insert_replies_with_the_fields_it_added() {
        let space = Space::new("s", DnfEngine::new());
        let mut fbb = FlatBufferBuilder::new();
        let int = wire::FieldType::Integer;
        let string = wire::FieldType::String;

        reply(&mut fbb, &space, "INSERT a = 1 MATCHING {id=1}");
        let response = root_as_response(fbb.finished_data()).unwrap();
        let added = response.reply_as_inserted().unwrap().added().unwrap();
        assert_eq!(fields(added), [("a", int, 0)]);

        reply(&mut fbb, &space, "INSERT a = 2 AND b = 'x' MATCHING {id=2}");
        let response = root_as_response(fbb.finished_data()).unwrap();
        let added = response.reply_as_inserted().unwrap().added().unwrap();
        assert_eq!(fields(added), [("b", string, 1)]);

        reply(&mut fbb, &space, "INSERT b = 'y' MATCHING {id=3}");
        let response = root_as_response(fbb.finished_data()).unwrap();
        assert!(response.reply_as_inserted().unwrap().added().is_none());
    }

    /// The matching documents, attributes in written order.
    #[test]
    fn a_match_replies_with_its_documents() {
        let space = Space::new("s", DnfEngine::new());
        let mut fbb = FlatBufferBuilder::new();
        reply(&mut fbb, &space, "INSERT a = 1 MATCHING {id=1, name='x'}");
        reply(&mut fbb, &space, "INSERT a = 2 MATCHING {id=2}");
        reply(&mut fbb, &space, "MATCH {a=1}");

        let response = root_as_response(fbb.finished_data()).unwrap();
        let documents = response.reply_as_documents().unwrap().documents();
        assert_eq!(documents.len(), 1);
        let attributes: Vec<_> = documents
            .get(0)
            .attributes()
            .unwrap()
            .iter()
            .map(|f| (f.key(), f.int(), f.string()))
            .collect();
        assert_eq!(
            attributes,
            [("id", Some(1), None), ("name", None, Some("x"))]
        );
    }

    #[test]
    fn a_describe_replies_with_the_fields() {
        let space = Space::new("s", DnfEngine::new());
        let mut fbb = FlatBufferBuilder::new();
        reply(
            &mut fbb,
            &space,
            "INSERT city = 'NYC' AND age > 3 MATCHING {}",
        );
        reply(&mut fbb, &space, "DESCRIBE");

        let response = root_as_response(fbb.finished_data()).unwrap();
        let described = response.reply_as_described().unwrap();
        // By name, each with the id it got: `age` and `city` were added in
        // that order.
        assert_eq!(
            fields(described.fields()),
            [
                ("age", wire::FieldType::Integer, 0),
                ("city", wire::FieldType::String, 1)
            ]
        );
        assert_eq!(described.epoch(), space.epoch());
    }

    #[test]
    fn a_welcome_gives_the_space_and_its_epoch() {
        let space = Space::new("s", DnfEngine::new());
        let mut fbb = FlatBufferBuilder::new();
        let response =
            root_as_response(encode_welcome(&mut fbb, 1, "rump", &space))
                .unwrap();
        let welcome = response.reply_as_welcome().unwrap();
        assert_eq!(welcome.space(), Some("s"));
        assert_eq!(welcome.epoch(), space.epoch());
    }

    #[test]
    fn a_failure_replies_with_its_reason_and_message() {
        let space = Space::new("s", DnfEngine::new());
        let mut fbb = FlatBufferBuilder::new();
        reply(&mut fbb, &space, "INSERT a = 1 MATCHING {}");
        reply(&mut fbb, &space, "INSERT a = 'x' MATCHING {}");

        let response = root_as_response(fbb.finished_data()).unwrap();
        let failed = response.reply_as_failed().unwrap();
        assert_eq!(failed.reason(), Reason::TypeMismatch);
        assert_eq!(failed.message(), "field a is integer, not string");
    }

    /// The builder is reused: a small reply after a big one is only itself.
    #[test]
    fn replies_reuse_the_builder() {
        let space = Space::new("s", DnfEngine::new());
        let mut fbb = FlatBufferBuilder::new();
        reply(&mut fbb, &space, "INSERT a = 1 MATCHING {id=1, name='x'}");
        reply(&mut fbb, &space, "MATCH {a=1}");
        let big = fbb.finished_data().len();
        reply(&mut fbb, &space, "INSERT a = 2 MATCHING {}");
        assert!(fbb.finished_data().len() < big);
        assert!(
            root_as_response(fbb.finished_data())
                .unwrap()
                .reply_as_inserted()
                .is_some()
        );
    }
}
