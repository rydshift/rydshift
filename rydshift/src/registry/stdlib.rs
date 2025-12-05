//! Standard library registry loading.
//!
//! This module handles loading rustdoc JSON for the Rust standard library (std/core)
//! and storing it in the database.

use super::convert::from_rustdoc_to_symbols;
use super::db::RydshiftDb;
use super::parser::RustdocJson;
use super::RegistryError;
use std::path::PathBuf;
use std::process::Command;

/// Standard library registry provider
pub struct StdlibRegistry;

/// Cache version string for stdlib - increment when format changes
const STDLIB_CACHE_VERSION: &str = "stdlib-v2";

impl StdlibRegistry {
    /// Load standard library symbols directly to the database.
    ///
    /// This method loads rustdoc JSON, converts items directly to SymbolInfo,
    /// and stores them in the SurrealDB database.
    ///
    /// The symbols are stored in the "std" table in the database.
    pub fn load_to_db(db: &RydshiftDb) -> Result<(), RegistryError> {
        // Check if rebuild is needed
        if !db.module_needs_rebuild("std", STDLIB_CACHE_VERSION)? {
            // Cache is up to date
            return Ok(());
        }

        // Load JSON using existing strategies
        let json = Self::load_json()?;

        // Convert to SymbolInfo
        let (symbols, impls) = from_rustdoc_to_symbols(&json)?;

        // Clear existing data (in case of rebuild)
        db.clear_module("std")?;

        // Store all symbols
        for (path, simple_name, symbol) in &symbols {
            // Generate a unique ID from the path
            let id = generate_symbol_id(path);
            db.store_symbol("std", &id, path, simple_name, symbol)?;
        }

        // Store all trait implementations
        for (type_path, trait_path, impl_info) in &impls {
            db.store_impl("std", type_path, trait_path, impl_info)?;
        }

        // Store metadata with version for cache invalidation
        db.store_meta("std", STDLIB_CACHE_VERSION, symbols.len())?;

        Ok(())
    }

    /// Load rustdoc JSON from available sources.
    fn load_json() -> Result<RustdocJson, RegistryError> {
        // Try loading from sysroot first
        if let Ok(sysroot) = get_sysroot() {
            let json_locations = [
                sysroot.join("share/doc/rust/json/std.json"),
                sysroot.join("share/doc/rust/json/core.json"),
            ];

            for path in &json_locations {
                if path.exists()
                    && let Ok(json) = RustdocJson::from_file(path) {
                        return Ok(json);
                    }
            }
        }

        // Try generating via cargo doc
        Self::generate_stdlib_json_file()
    }

    /// Generate stdlib JSON file and return the parsed JSON.
    fn generate_stdlib_json_file() -> Result<RustdocJson, RegistryError> {
        // Check if nightly toolchain is available
        let nightly_check = Command::new("rustup")
            .args(["run", "nightly", "rustc", "--version"])
            .output();

        if nightly_check.is_err() || !nightly_check.as_ref().unwrap().status.success() {
            return Err(RegistryError::StdlibGeneration(
                "Nightly toolchain not available. Install with: rustup toolchain install nightly"
                    .to_string(),
            ));
        }

        // Create a temporary project to generate std docs
        let temp_dir = std::env::temp_dir().join("rydshift-stdlib-gen");

        // Clean up any previous attempt
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir)?;

        // Write minimal Cargo.toml
        std::fs::write(
            temp_dir.join("Cargo.toml"),
            r#"[package]
name = "stdlib-gen"
version = "0.1.0"
edition = "2021"

[lib]
path = "lib.rs"
"#,
        )?;

        // Write minimal lib.rs that uses std types
        std::fs::write(
            temp_dir.join("lib.rs"),
            r#"//! Minimal crate for generating std documentation
pub use std::*;
"#,
        )?;

        // Run cargo +nightly doc --output-format json
        let output = Command::new("cargo")
            .args([
                "+nightly",
                "doc",
                "--output-format",
                "json",
                "-Z",
                "unstable-options",
            ])
            .current_dir(&temp_dir)
            .output()?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(RegistryError::StdlibGeneration(format!(
                "cargo doc failed: {}",
                stderr
            )));
        }

        // Load the generated JSON
        let json_path = temp_dir.join("target/doc/stdlib_gen.json");

        if !json_path.exists() {
            return Err(RegistryError::StdlibGeneration(
                "Generated JSON file not found".to_string(),
            ));
        }

        let json = RustdocJson::from_file(&json_path)?;

        // Clean up temp directory
        let _ = std::fs::remove_dir_all(&temp_dir);

        Ok(json)
    }
}

/// Generate a unique symbol ID from a path.
fn generate_symbol_id(path: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

/// Get the Rust sysroot path
fn get_sysroot() -> Result<PathBuf, RegistryError> {
    let output = Command::new("rustc")
        .args(["--print", "sysroot"])
        .output()?;

    if !output.status.success() {
        return Err(RegistryError::Sysroot);
    }

    let sysroot = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(PathBuf::from(sysroot))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_sysroot() {
        // This should work if rustc is installed
        let result = get_sysroot();
        if let Ok(sysroot) = result {
            assert!(sysroot.exists());
        }
    }
}
