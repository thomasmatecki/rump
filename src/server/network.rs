//! Accepts commands over a socket, like redis or a database.

use std::io;

use super::space::Space;

/// Serves commands against `space`.
///
/// TODO(#18): listen and serve; for now it fails straight away.
pub fn serve(_space: &Space) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "network mode is not implemented yet (#18); use --console",
    ))
}
