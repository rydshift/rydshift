//! Standard library registry loading.
//!
//! This module handles loading rustdoc JSON for the Rust standard library (std/core)
//! and storing it in the database. Each crate gets its own table.
//! Re-exports (e.g. `std::option::Option` → `core::option::Option`) are stored
//! as record links to avoid duplication.

use super::RegistryError;
use super::convert::from_rustdoc_to_symbols;
use super::db::{ModuleRecord, RydshiftDb, generate_record_id};
use super::parser::RustdocJson;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// Standard library registry provider
pub struct StdlibRegistry;

/// Cache version string for stdlib - increment when format changes
const STDLIB_CACHE_VERSION: &str = "stdlib-v5";

/// Directory holding `core.json` and `std.json`: the `rust-docs-json` component of the
/// toolchain rydshift was built with, unless `RYDSHIFT_RUSTDOC_JSON_DIR` overrides it.
pub(crate) fn rustdoc_json_dir() -> PathBuf {
    std::env::var_os("RYDSHIFT_RUSTDOC_JSON_DIR").map_or_else(
        || PathBuf::from(env!("RYDSHIFT_RUSTDOC_JSON_DIR")),
        PathBuf::from,
    )
}

impl StdlibRegistry {
    /// Load standard library symbols into the database.
    ///
    /// Loads `core` and `std` as separate tables. Re-exports in `std` that
    /// originate from `core` are stored as record links, so `core` loads first.
    pub fn load_to_db(db: &RydshiftDb) -> Result<(), RegistryError> {
        for crate_name in ["core", "std"] {
            let path = rustdoc_json_dir().join(format!("{crate_name}.json"));
            if !path.exists() {
                return Err(RegistryError::MissingRustdocJson(path));
            }
            let cache_key = json_cache_key(&path)?;
            if db.module_needs_rebuild(crate_name, &cache_key)? {
                let json = RustdocJson::from_file(&path)?;
                Self::store_crate(db, crate_name, &json, &cache_key)?;
            }
        }
        Ok(())
    }

    /// Replace a crate's table with the symbols, impls and re-exports in its JSON.
    fn store_crate(
        db: &RydshiftDb,
        table: &str,
        json: &RustdocJson,
        cache_key: &str,
    ) -> Result<(), RegistryError> {
        let converted = from_rustdoc_to_symbols(json)?;

        let symbols = converted
            .symbols
            .into_iter()
            .map(|(path, simple_name, symbol)| ModuleRecord::Symbol {
                path,
                simple_name,
                symbol,
            });
        let impls = converted
            .impls
            .into_iter()
            .map(|(type_path, trait_path, impl_info)| ModuleRecord::Impl {
                type_path,
                trait_path,
                impl_info,
            });
        let blanket_impls = converted
            .blanket_impls
            .into_iter()
            .map(|(impl_trait, bound_trait)| ModuleRecord::BlanketImpl {
                impl_trait,
                bound_trait,
            });

        // Re-exports from another crate are stored as links to that crate's table.
        let reexports = json.index.values().filter_map(|item| {
            let use_item = item.inner.use_.as_ref()?;
            let source_crate = use_item.source.split("::").next()?;
            if source_crate.is_empty() || source_crate == table {
                return None;
            }
            let path = json.paths.get(&item.id).map_or_else(
                || format!("{table}::{}", use_item.name),
                |item_path| item_path.path.join("::"),
            );
            Some(ModuleRecord::Reexport {
                path,
                simple_name: use_item.name.clone(),
                source_table: source_crate.to_string(),
                source_id: generate_record_id(&use_item.source),
            })
        });

        db.replace_module(
            table,
            symbols.chain(impls).chain(blanket_impls).chain(reexports),
            cache_key,
        )
    }
}

/// Cache key for a rustdoc JSON file. Rustup never rewrites a component in place, so
/// path, size and mtime change whenever the toolchain or the override directory does.
fn json_cache_key(path: &Path) -> Result<String, RegistryError> {
    let metadata = std::fs::metadata(path)?;
    let modified = metadata
        .modified()?
        .duration_since(UNIX_EPOCH)
        .map_err(std::io::Error::other)?
        .as_nanos();
    Ok(format!(
        "{STDLIB_CACHE_VERSION}-{}-{}-{modified}",
        path.display(),
        metadata.len()
    ))
}
