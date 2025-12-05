//! Rustdoc JSON Type Registry
//!
//! This module provides type information for external dependencies by parsing
//! rustdoc JSON output. It serves as a fallback lookup mechanism for the
//! semantic analyzer when types are not found in the local symbol table.

mod convert;
mod db;
mod parser;
mod query;
mod stdlib;
mod types;

use std::collections::HashMap;

pub use db::RydshiftDb;
pub use stdlib::StdlibRegistry;
pub use types::*;

/// The main type registry - stores type information from rustdoc JSON
#[derive(Debug, Default, Clone)]
pub struct TypeRegistry {
    /// All registered items by their rustdoc ID
    pub(crate) items: HashMap<ItemId, RegistryItem>,

    /// Lookup by fully qualified path (e.g., "std::vec::Vec")
    pub(crate) by_path: HashMap<String, ItemId>,

    /// Lookup by simple name (e.g., "Vec" -> multiple possibilities)
    pub(crate) by_simple_name: HashMap<String, Vec<ItemId>>,

    /// Crate name to root module ID
    pub(crate) crates: HashMap<String, ItemId>,

    /// Trait implementations: (type_path, trait_path) -> impl details
    pub(crate) trait_impls: HashMap<(String, String), ImplInfo>,
}

impl TypeRegistry {
    /// Create a new empty registry
    pub fn new() -> Self {
        Self::default()
    }

    /// Merge another registry into this one
    pub fn merge(&mut self, other: TypeRegistry) {
        self.items.extend(other.items);
        self.by_path.extend(other.by_path);
        for (name, ids) in other.by_simple_name {
            self.by_simple_name.entry(name).or_default().extend(ids);
        }
        self.crates.extend(other.crates);
        self.trait_impls.extend(other.trait_impls);
    }
}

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
