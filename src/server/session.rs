//! Sessions and the spaces they use.
//!
//! [`Session`] is one connection to the server, from the network or the
//! console, and uses one space at a time.

use super::space::Space;

/// The space a new session uses.
pub const DEFAULT_SPACE: &str = "default";

/// One connection to the server: a network client, or the `--console`.
pub struct Session<'a> {
    /// The space this session's commands run against.
    space: &'a Space<'a>,
}

impl<'a> Session<'a> {
    /// A session using `space`; the server starts sessions on
    /// [`DEFAULT_SPACE`].
    pub fn new(space: &'a Space<'a>) -> Self {
        Session { space }
    }

    /// The space this session uses.
    pub fn space(&self) -> &'a Space<'a> {
        self.space
    }
}
