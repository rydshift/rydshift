//! External Symbol Registry
//!
//! This module provides type information for external dependencies by parsing
//! rustdoc JSON output and storing symbols in a SurrealDB-backed database.
//! It serves as the primary lookup mechanism for the semantic analyzer when
//! types are not found in the local symbol table.

mod convert;
mod db;
mod parser;
mod stdlib;
mod symbol;

pub use db::RydshiftDb;
pub use symbol::*;

/// Return the trailing segment of a `::`-separated path.
///
/// Rustdoc writes paths as they appear in source (`result::Result`, `Display`), while
/// the rest of the compiler identifies types and traits by their simple name.
pub(crate) fn simple_path_name(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or(path)
}

/// Registry errors
#[derive(Debug)]
pub enum RegistryError {
    /// I/O error reading files
    Io(std::io::Error),
    /// JSON parsing error
    Parse(String),
    /// Stdlib rustdoc JSON is absent from the configured directory
    MissingRustdocJson(std::path::PathBuf),
    /// Unsupported rustdoc JSON format version
    InvalidFormat { expected: u32, found: u32 },
}

impl std::fmt::Display for RegistryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "I/O error: {}", e),
            Self::Parse(msg) => write!(f, "Parse error: {}", msg),
            Self::MissingRustdocJson(path) => write!(
                f,
                "{} not found: build rydshift inside the workspace so rustup installs the \
                 `rust-docs-json` component from rust-toolchain.toml, or set RYDSHIFT_RUSTDOC_JSON_DIR",
                path.display()
            ),
            Self::InvalidFormat { expected, found } => {
                write!(
                    f,
                    "Unsupported rustdoc JSON format version: expected {}, found {}",
                    expected, found
                )
            }
        }
    }
}

impl std::error::Error for RegistryError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for RegistryError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
