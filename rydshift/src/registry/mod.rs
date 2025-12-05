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
pub use stdlib::StdlibRegistry;
pub use symbol::*;

/// Registry errors
#[derive(Debug)]
pub enum RegistryError {
    /// I/O error reading files
    Io(std::io::Error),
    /// JSON parsing error
    Parse(String),
    /// Could not determine Rust sysroot
    Sysroot,
    /// Failed to generate stdlib JSON
    StdlibGeneration(String),
    /// Unsupported rustdoc JSON format version
    InvalidFormat { expected: u32, found: u32 },
}

impl std::fmt::Display for RegistryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "I/O error: {}", e),
            Self::Parse(msg) => write!(f, "Parse error: {}", msg),
            Self::Sysroot => write!(f, "Could not determine Rust sysroot"),
            Self::StdlibGeneration(msg) => write!(f, "Failed to generate stdlib JSON: {}", msg),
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
