//! Sessions and the spaces they use.
//!
//! [`Session`] is one connection to the server, from the network or the
//! console, and uses one space at a time.

use std::sync::Arc;

use super::space::Space;

/// The space a new session uses.
pub const DEFAULT_SPACE: &str = "default";

/// One connection to the server: a network client, or the `--console`.
pub struct Session {
    /// The space this session's commands run against, shared with every
    /// other session using it.
    space: Arc<Space>,
}

impl Session {
    /// A session using `space`, as [`Registry::open`] returns it; the
    /// server starts sessions on [`DEFAULT_SPACE`].
    ///
    /// [`Registry::open`]: super::registry::Registry::open
    pub fn new(space: Arc<Space>) -> Self {
        Session { space }
    }

    /// The space this session uses.
    pub fn space(&self) -> &Space {
        &self.space
    }
}
