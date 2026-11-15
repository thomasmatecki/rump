//! Accepts commands over a socket, like redis or a database.

use std::io;

use super::registry::Registry;

/// Serves commands, each connection a session opening spaces from
/// `registry`.
///
/// TODO(#18): listen and serve; for now it fails straight away.
pub fn serve(_registry: &Registry) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "network mode is not implemented yet (#18); use --console",
    ))
}
