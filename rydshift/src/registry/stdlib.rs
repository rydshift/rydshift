//! Standard library registry loading.
//!
//! This module handles loading rustdoc JSON for the Rust standard library (std/core)
//! and storing it in the database. Each crate gets its own table.
//! Re-exports (e.g. `std::option::Option` → `core::option::Option`) are stored
//! as record links to avoid duplication.

use super::RegistryError;
use super::convert::from_rustdoc_to_symbols;
use super::db::RydshiftDb;
use super::parser::RustdocJson;
use std::path::PathBuf;
use std::process::Command;

/// Standard library registry provider
pub struct StdlibRegistry;

/// Cache version string for stdlib - increment when format changes
const STDLIB_CACHE_VERSION: &str = "stdlib-v3";

impl StdlibRegistry {
    /// Load standard library symbols into the database.
    ///
    /// Loads `core` and `std` as separate tables. Re-exports in `std` that
    /// originate from `core` are stored as record links.
    pub fn load_to_db(db: &RydshiftDb) -> Result<(), RegistryError> {
        // Load core first (it's the base crate)
        if db.module_needs_rebuild("core", STDLIB_CACHE_VERSION)? {
            if let Some(json) = Self::load_json_for("core")? {
                Self::store_crate(db, "core", &json)?;
            }
        }

        // Load std (re-exports from core will be stored as record links)
        if db.module_needs_rebuild("std", STDLIB_CACHE_VERSION)? {
            if let Some(json) = Self::load_json_for("std")? {
                Self::store_crate(db, "std", &json)?;
            }
        }

        Ok(())
    }

    /// Store a single crate's symbols into its table.
    fn store_crate(db: &RydshiftDb, table: &str, json: &RustdocJson) -> Result<(), RegistryError> {
        let (symbols, impls, blanket_impls) = from_rustdoc_to_symbols(json)?;

        db.clear_module(table)?;

        for (path, simple_name, symbol) in &symbols {
            let id = generate_symbol_id(path);
            db.store_symbol(table, &id, path, simple_name, symbol)?;
        }

        for (type_path, trait_path, impl_info) in &impls {
            db.store_impl(table, type_path, trait_path, impl_info)?;
        }

        for (impl_trait, bound_trait) in &blanket_impls {
            let _ = db.store_blanket_impl(table, impl_trait, bound_trait);
        }

        // Store re-exports as record links
        for item in json.index.values() {
            if let Some(use_item) = &item.inner.use_ {
                let alias = &use_item.name;
                let source = &use_item.source;

                // Determine which crate the source belongs to
                let source_crate = source.split("::").next().unwrap_or("");
                if !source_crate.is_empty() && source_crate != table {
                    // This is a re-export from another crate — store as record link
                    let reexport_path = if let Some(item_path) = json.paths.get(&item.id) {
                        item_path.path.join("::")
                    } else {
                        format!("{}::{}", table, alias)
                    };
                    let source_id = generate_symbol_id(source);
                    let _ =
                        db.store_reexport(table, &reexport_path, alias, source_crate, &source_id);
                }
            }
        }

        db.store_meta(table, STDLIB_CACHE_VERSION, symbols.len())?;

        Ok(())
    }

    /// Load rustdoc JSON for a specific crate from the sysroot.
    /// Requires the `rust-docs-json` component to be installed.
    fn load_json_for(crate_name: &str) -> Result<Option<RustdocJson>, RegistryError> {
        let filename = format!("{}.json", crate_name);

        // Try nightly sysroot first (rust-docs-json component)
        if let Ok(nightly_sysroot) = get_nightly_sysroot() {
            let path = nightly_sysroot.join("share/doc/rust/json").join(&filename);
            if path.exists() {
                match RustdocJson::from_file(&path) {
                    Ok(json) => return Ok(Some(json)),
                    Err(e) => eprintln!("Note: Failed to parse {}: {}", path.display(), e),
                }
            }
        }

        // Try stable sysroot as fallback
        if let Ok(sysroot) = get_sysroot() {
            let path = sysroot.join("share/doc/rust/json").join(&filename);
            if path.exists() {
                match RustdocJson::from_file(&path) {
                    Ok(json) => return Ok(Some(json)),
                    Err(e) => eprintln!("Note: Failed to parse {}: {}", path.display(), e),
                }
            }
        }

        // Try to install the component automatically
        if Self::install_rust_docs_json().is_ok() {
            if let Ok(nightly_sysroot) = get_nightly_sysroot() {
                let path = nightly_sysroot.join("share/doc/rust/json").join(&filename);
                if path.exists() {
                    if let Ok(json) = RustdocJson::from_file(&path) {
                        return Ok(Some(json));
                    }
                }
            }
        }

        Err(RegistryError::StdlibGeneration(format!(
            "Could not find {filename}. Install with: rustup component add rust-docs-json --toolchain {}",
            active_toolchain()
        )))
    }

    /// Try to install rust-docs-json component on the active toolchain.
    fn install_rust_docs_json() -> Result<(), RegistryError> {
        let output = Command::new("rustup")
            .args([
                "component",
                "add",
                "rust-docs-json",
                "--toolchain",
                &active_toolchain(),
            ])
            .output()?;

        if output.status.success() {
            Ok(())
        } else {
            Err(RegistryError::StdlibGeneration(
                "Failed to install rust-docs-json component".to_string(),
            ))
        }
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

/// The toolchain rustdoc JSON is read from.
///
/// Resolves whatever `rust-toolchain.toml` pins rather than hardcoding
/// `nightly`: a bare `nightly` can name a different, stale install than the
/// one the project builds with, so the registry would silently read the wrong
/// `core.json` (or none at all).
pub(crate) fn active_toolchain() -> String {
    Command::new("rustup")
        .args(["show", "active-toolchain"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| {
            String::from_utf8_lossy(&o.stdout)
                .split_whitespace()
                .next()
                .map(str::to_string)
        })
        .unwrap_or_else(|| "nightly".to_string())
}

/// Get the sysroot of the active (pinned) toolchain
fn get_nightly_sysroot() -> Result<PathBuf, RegistryError> {
    let output = Command::new("rustup")
        .args(["run", &active_toolchain(), "rustc", "--print", "sysroot"])
        .output()?;

    if !output.status.success() {
        return Err(RegistryError::Sysroot);
    }

    let sysroot = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(PathBuf::from(sysroot))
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
