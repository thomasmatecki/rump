//! Agreeing on a protocol version. The first request on a connection is
//! `Hello`, offering the highest version the client speaks; the server
//! answers `Welcome` with the version both then use, the lower of the two,
//! or `Failed` if that's below what it still speaks.
//!
//! FlatBuffers keeps old and new messages readable both ways, so most
//! schema changes need no new version. One does when an older peer would
//! misread what it can read: a new command it would reject, or a field it
//! would ignore that changes what a message means. A peer uses such a
//! change only when the connection's version is at least the one that
//! brought it.

use flatbuffers::FlatBufferBuilder;

use crate::core::wire::{self, DecodeError};

/// The highest protocol version this build speaks.
pub const PROTOCOL_VERSION: u16 = 2;

/// The version that brought boolean values: `Term.bools`, `Field.bool` and
/// `AttributeType.Boolean`. A server older than it would read a term of
/// booleans as an empty set, and a field of one as having no value, so a
/// client sends booleans only on a connection at least this version.
pub const BOOLEAN_VERSION: u16 = 2;

/// The lowest protocol version this build still speaks.
pub const MIN_PROTOCOL_VERSION: u16 = 1;

/// The client offered only versions below [`MIN_PROTOCOL_VERSION`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error(
    "protocol version {offered} is unsupported: this server speaks \
     {MIN_PROTOCOL_VERSION} to {PROTOCOL_VERSION}"
)]
pub struct UnsupportedVersion {
    pub offered: u16,
}

/// The version a connection uses when the client offers `offered`.
pub fn negotiate(offered: u16) -> Result<u16, UnsupportedVersion> {
    if offered < MIN_PROTOCOL_VERSION {
        return Err(UnsupportedVersion { offered });
    }
    Ok(offered.min(PROTOCOL_VERSION))
}

/// A `Hello` offering `version`, from the client named `client`.
pub fn encode_hello(version: u16, client: &str) -> Vec<u8> {
    let mut fbb = FlatBufferBuilder::new();
    let client = Some(fbb.create_string(client));
    let hello =
        wire::Hello::create(&mut fbb, &wire::HelloArgs { version, client });
    let request = wire::Request::create(
        &mut fbb,
        &wire::RequestArgs {
            command_type: wire::Command::Hello,
            command: Some(hello.as_union_value()),
        },
    );
    wire::finish_request_buffer(&mut fbb, request);
    fbb.finished_data().to_vec()
}

/// Verifies `bytes` as a `Request` holding a `Hello`, and reads it.
pub fn decode_hello(bytes: &[u8]) -> Result<wire::Hello<'_>, DecodeError> {
    wire::root_as_request(bytes)?
        .command_as_hello()
        .ok_or(DecodeError::ExpectedHello)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lower_version_wins() {
        assert_eq!(negotiate(PROTOCOL_VERSION), Ok(PROTOCOL_VERSION));
        assert_eq!(negotiate(PROTOCOL_VERSION + 5), Ok(PROTOCOL_VERSION));
        assert_eq!(negotiate(0), Err(UnsupportedVersion { offered: 0 }));
    }

    #[test]
    fn hello_reads_back() {
        let bytes = encode_hello(7, "test 0.1");
        let hello = decode_hello(&bytes).unwrap();
        assert_eq!((hello.version(), hello.client()), (7, Some("test 0.1")));
    }

    #[test]
    fn a_command_is_not_a_hello() {
        let command = crate::core::commands::Command::Describe { space: None };
        let bytes = wire::encode(&command);
        assert_eq!(
            decode_hello(&bytes).err(),
            Some(DecodeError::ExpectedHello)
        );
    }

    /// `Hello` opens a connection; [`wire::decode`] doesn't take it as a
    /// command.
    #[test]
    fn a_hello_is_not_a_command() {
        let bytes = encode_hello(PROTOCOL_VERSION, "test");
        assert_eq!(
            wire::decode(&bytes).err(),
            Some(DecodeError::UnexpectedHello)
        );
    }
}
