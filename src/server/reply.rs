//! Responses in their wire form: what the server sends back for each
//! request. A client reads one in place with
//! [`root_as_response`](crate::core::wire::root_as_response).
//!
//! Each function writes into a [`FlatBufferBuilder`] the connection keeps
//! and reuses, clearing it first, so a reply allocates only when it's
//! bigger than any before it.

use flatbuffers::{FlatBufferBuilder, UnionWIPOffset, WIPOffset};

use crate::core::expr::error::ExprError;
use crate::core::schema::{Schema, Type};
use crate::core::wire::{self, DecodeError, Reason};

use super::engine::Response;
use super::space::ExecuteError;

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
    space: &str,
) -> &'b [u8] {
    fbb.reset();
    let server = Some(fbb.create_string(server));
    let space = Some(fbb.create_string(space));
    let welcome = wire::Welcome::create(
        fbb,
        &wire::WelcomeArgs {
            version,
            server,
            space,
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
        Response::Inserted => {
            let inserted = wire::Inserted::create(fbb, &wire::InsertedArgs {});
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
    schema: &Schema,
) -> WIPOffset<wire::Described<'fbb>> {
    let attributes: Vec<_> = schema
        .iter()
        .map(|(name, ty)| {
            let name = Some(fbb.create_string(name));
            let kind = match ty {
                Type::String => wire::AttributeType::String,
                Type::Integer => wire::AttributeType::Integer,
                Type::Boolean => wire::AttributeType::Boolean,
            };
            wire::Attribute::create(fbb, &wire::AttributeArgs { name, kind })
        })
        .collect();
    let attributes = Some(fbb.create_vector(&attributes));
    wire::Described::create(fbb, &wire::DescribedArgs { attributes })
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
        space.execute(command, |result| {
            encode_reply(fbb, &result);
        });
    }

    #[test]
    fn an_insert_replies_inserted() {
        let space = Space::new("s", DnfEngine::new());
        let mut fbb = FlatBufferBuilder::new();
        reply(&mut fbb, &space, "INSERT a = 1 MATCHING {id=1}");
        let response = root_as_response(fbb.finished_data()).unwrap();
        assert!(response.reply_as_inserted().is_some());
    }

    /// The matching documents, fields in written order.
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
        let fields: Vec<_> = documents
            .get(0)
            .fields()
            .unwrap()
            .iter()
            .map(|f| (f.key(), f.int(), f.string()))
            .collect();
        assert_eq!(fields, [("id", Some(1), None), ("name", None, Some("x"))]);
    }

    #[test]
    fn a_describe_replies_with_the_attributes() {
        let space = Space::new("s", DnfEngine::new());
        let mut fbb = FlatBufferBuilder::new();
        reply(
            &mut fbb,
            &space,
            "INSERT city = 'NYC' AND age > 3 MATCHING {}",
        );
        reply(&mut fbb, &space, "DESCRIBE");

        let response = root_as_response(fbb.finished_data()).unwrap();
        let attributes: Vec<_> = response
            .reply_as_described()
            .unwrap()
            .attributes()
            .iter()
            .map(|a| (a.name(), a.kind()))
            .collect();
        assert_eq!(
            attributes,
            [
                ("age", wire::AttributeType::Integer),
                ("city", wire::AttributeType::String)
            ]
        );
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
        assert_eq!(failed.message(), "attribute a is integer, not string");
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
