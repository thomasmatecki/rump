//! The language and the index, shared by the client and the server.

pub mod assignment;
pub mod commands;
pub mod decimal;
pub mod document;
pub mod expr;
pub mod index;
pub mod lexer;
pub mod logging;
pub mod repl;
pub mod request;
pub mod schema;
#[cfg(feature = "traces")]
pub mod telemetry;
pub mod term;
pub mod value;
pub mod wire;
