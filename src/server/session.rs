//! Sessions and the spaces they use.
//!
//! [`Session`] is one connection to the server, from the network or the
//! console, and uses one space at a time.

use std::sync::Arc;

use crate::core::request::Request;

use super::engine::Response;
use super::registry::Registry;
use super::space::{ExecuteError, Space};

/// The space a new session uses.
pub const DEFAULT_SPACE: &str = "default";

/// One connection to the server: a network client, or the `--console`.
pub struct Session<'r> {
    /// Where the session finds the spaces its commands name.
    registry: &'r Registry,
    /// The space this session's commands run against, shared with every
    /// other session using it.
    space: Arc<Space>,
}

impl<'r> Session<'r> {
    /// A session using [`DEFAULT_SPACE`], opened from `registry`.
    pub fn new(registry: &'r Registry) -> Self {
        Session {
            registry,
            space: registry.open(DEFAULT_SPACE),
        }
    }

    /// The space this session uses.
    pub fn space(&self) -> &Space {
        &self.space
    }

    /// Runs `request` in the session's space, or for a `DESCRIBE` that names
    /// one, in that space. Fails if the named space isn't open.
    #[tracing::instrument(
        name = "session",
        level = "debug",
        skip_all,
        err(level = "debug")
    )]
    pub fn execute(
        &self,
        request: Request,
    ) -> Result<Response<'_>, ExecuteError> {
        // The schema is copied, so the reply doesn't borrow the space `get`
        // returns, which only lives for this arm. Borrow through the `Arc`: no
        // refcount traffic per command.
        if let Request::Describe {
            space: Some(name),
            from,
        } = &request
        {
            return match self.registry.get(name) {
                Some(space) => Ok(Response::Schema(space.describe(*from))),
                None => Err(ExecuteError::NoSuchSpace(name.to_string())),
            };
        }

        self.space.execute(request)
    }
}
