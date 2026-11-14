//! Accepts commands over a socket, like redis or a database.

use std::io;
use std::sync::RwLock;

use super::engine::Engine;

/// Serves commands against `engine`, the process's one engine.
///
/// TODO(#18): listen and serve; for now it fails straight away.
pub fn serve(_engine: &RwLock<dyn Engine>) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "network mode is not implemented yet (#18); use --console",
    ))
}
