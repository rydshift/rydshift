//! Central SurrealDB client for rydshift.
//!
//! Architecture:
//! - Namespace: `rydshift`
//! - Database: per-project (based on project path)
//! - Tables: one per module (e.g., `stdlib`, `mymodule`, etc.)
//!
//! Each table contains all data for that module: items, impls, and metadata.
//! Record IDs use prefixes to distinguish types:
//! - `symbol:{id}` - Type/function definitions
//! - `impl:{type}:{trait}` - Trait implementations
//! - `meta` - Table metadata (hash, timestamp)

use super::RegistryError;
use crate::registry::{ImplInfo, SymbolInfo};
use std::sync::{Mutex, OnceLock};
use tokio::runtime::Runtime;

/// Get or create a shared tokio runtime for blocking on async operations
fn get_runtime() -> &'static Runtime {
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| Runtime::new().expect("Failed to create tokio runtime"))
}

/// Block on an async operation using the shared tokio runtime
fn block_on<F: std::future::Future>(f: F) -> F::Output {
    get_runtime().block_on(f)
}
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use surrealdb::Surreal;
use surrealdb::engine::local::{Db, RocksDb};
use surrealdb_types::SurrealValue;

#[derive(Debug, SurrealValue)]
struct CountResult {
    count: usize,
}

/// In-memory caches for hot read paths.
///
/// Stdlib data never changes after the registry is loaded, so per-process
/// memoization turns hundreds of SurrealDB queries per method-resolution call
/// into one upfront query. Without this, large source files take 10+ minutes
/// to compile.
#[derive(Default)]
struct ReadCache {
    /// (table, type_path) → impls list
    impls_for_type: HashMap<(String, String), Vec<(String, ImplInfo)>>,
    /// table → blanket impls
    blanket_impls: HashMap<String, Vec<(String, String)>>,
    /// (table, path) → symbol (None means "looked up, not found")
    symbol_by_path: HashMap<(String, String), Option<SymbolInfo>>,
    /// (table, simple_name) → matching symbols
    symbols_by_name: HashMap<(String, String), Vec<SymbolInfo>>,
    /// (table, type_path, method_name) → method symbol (None means "not found")
    find_method: HashMap<(String, String, String), Option<SymbolInfo>>,
}

/// Central SurrealDB client for rydshift
pub struct RydshiftDb {
    db: Arc<Surreal<Db>>,
    project_name: String,
    cache: Mutex<ReadCache>,
}

/// Record types stored in module tables
#[derive(Debug, Clone, Serialize, Deserialize, SurrealValue)]
#[serde(tag = "kind")]
pub enum ModuleRecord {
    /// A symbol definition (struct, enum, function, trait, etc.)
    Symbol {
        path: String,
        simple_name: String,
        symbol: SymbolInfo,
    },
    /// A trait implementation
    Impl {
        type_path: String,
        trait_path: String,
        impl_info: ImplInfo,
    },
    /// A blanket impl: "any type implementing `bound_trait` gets `impl_trait`'s methods".
    /// e.g. `impl<T: Display> ToString for T` → bound=Display, impl_trait=ToString
    BlanketImpl {
        /// The trait that gets implemented (e.g. "ToString", "core::fmt::ToString")
        impl_trait: String,
        /// The bound trait required (e.g. "Display", "core::fmt::Display")
        bound_trait: String,
    },
    /// A re-export pointing to a symbol in another crate's table.
    /// e.g. `std::option::Option` → record link to `core` table.
    Reexport {
        path: String,
        simple_name: String,
        /// The source table (e.g. "core")
        source_table: String,
        /// The symbol ID in the source table
        source_id: String,
    },
    /// Table metadata for cache invalidation
    Meta {
        source_hash: String,
        created_at: String,
        item_count: usize,
    },
}

impl RydshiftDb {
    /// Get the default database directory path
    pub fn default_db_path() -> PathBuf {
        dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from(".cache"))
            .join("rydshift")
            .join("db")
    }

    /// Open or create the database for a project
    pub fn open(db_path: &Path, project_path: &Path) -> Result<Self, RegistryError> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let project_name = Self::project_name_from_path(project_path);

        let db: Surreal<Db> = block_on(async {
            Surreal::new::<RocksDb>(db_path.to_string_lossy().as_ref())
                .await
                .map_err(|e| RegistryError::Parse(format!("Failed to open SurrealDB: {}", e)))
        })?;

        let project_name_clone = project_name.clone();
        block_on(async {
            db.use_ns("rydshift")
                .use_db(&project_name_clone)
                .await
                .map_err(|e| RegistryError::Parse(format!("Failed to use namespace/db: {}", e)))
        })?;

        // Define indexes on stdlib tables so name/path/type lookups don't
        // table-scan 50K+ symbol records. The cost dominated semantic analysis
        // before this — every method call did O(N) scans.
        for table in ["std", "core"] {
            for stmt in [
                format!(
                    "DEFINE INDEX IF NOT EXISTS {tbl}_simple_name ON TABLE {tbl} FIELDS simple_name;",
                    tbl = table
                ),
                format!(
                    "DEFINE INDEX IF NOT EXISTS {tbl}_path ON TABLE {tbl} FIELDS path;",
                    tbl = table
                ),
                format!(
                    "DEFINE INDEX IF NOT EXISTS {tbl}_type_path ON TABLE {tbl} FIELDS type_path;",
                    tbl = table
                ),
                format!(
                    "DEFINE INDEX IF NOT EXISTS {tbl}_kind ON TABLE {tbl} FIELDS kind;",
                    tbl = table
                ),
            ] {
                let _ = block_on(async { db.query(stmt).await });
            }
        }

        Ok(Self {
            db: Arc::new(db),
            project_name,
            cache: Mutex::new(ReadCache::default()),
        })
    }

    /// Open with the default db path
    pub fn open_default(project_path: &Path) -> Result<Self, RegistryError> {
        Self::open(&Self::default_db_path(), project_path)
    }

    /// Get the current project/database name
    pub fn project_name(&self) -> &str {
        &self.project_name
    }

    fn project_name_from_path(path: &Path) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let mut hasher = DefaultHasher::new();
        canonical.hash(&mut hasher);
        let hash = hasher.finish();

        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("project");

        format!("{}_{:x}", name, hash)
    }

    // ========================================================================
    // Generic module operations (works for any table: stdlib, local modules, etc.)
    // ========================================================================

    /// Check if a module table needs rebuild based on hash.
    /// Returns Ok(true) if the table needs to be rebuilt (including when stale/corrupt data is found).
    pub fn module_needs_rebuild(&self, table: &str, new_hash: &str) -> Result<bool, RegistryError> {
        let table_owned = table.to_string();
        let record: Option<ModuleRecord> =
            match block_on(async { self.db.select((&table_owned, "meta")).await }) {
                Ok(r) => r,
                Err(_) => {
                    // Stale or incompatible data (e.g. SurrealDB version upgrade) — force rebuild
                    let _ = self.clear_module(table);
                    return Ok(true);
                }
            };

        match record {
            Some(ModuleRecord::Meta { source_hash, .. }) => Ok(source_hash != new_hash),
            Some(_) => {
                let _ = self.clear_module(table);
                Ok(true)
            }
            None => Ok(true),
        }
    }

    /// Check if a module table needs rebuild based on source file contents.
    /// This is a convenience method that combines hash_file with module_needs_rebuild.
    #[allow(dead_code)] // Public API for external use
    pub fn module_needs_rebuild_from_file(
        &self,
        table: &str,
        source_path: &Path,
    ) -> Result<bool, RegistryError> {
        let current_hash = hash_file(source_path)?;
        self.module_needs_rebuild(table, &current_hash)
    }

    /// Clear all records from a module table
    pub fn clear_module(&self, table: &str) -> Result<(), RegistryError> {
        let table_owned = table.to_string();
        // Drop any cached reads for this table — they're now stale.
        {
            let mut cache = self.cache.lock().unwrap();
            cache.blanket_impls.remove(table);
            cache.impls_for_type.retain(|(t, _), _| t != table);
            cache.symbol_by_path.retain(|(t, _), _| t != table);
            cache.symbols_by_name.retain(|(t, _), _| t != table);
            cache.find_method.retain(|(t, _, _), _| t != table);
        }
        block_on(async {
            // Delete all records; ignore errors (table may not exist yet)
            let _: Result<Vec<surrealdb_types::Value>, _> = self.db.delete(&table_owned).await;
            Ok(())
        })
    }

    /// Store a symbol in a module table
    pub fn store_symbol(
        &self,
        table: &str,
        id: &str,
        path: &str,
        simple_name: &str,
        symbol: &SymbolInfo,
    ) -> Result<(), RegistryError> {
        let record = ModuleRecord::Symbol {
            path: path.to_string(),
            simple_name: simple_name.to_string(),
            symbol: symbol.clone(),
        };

        let table_owned = table.to_string();
        let record_id = format!("symbol:{}", id);
        let project = self.project_name().to_string();

        // Upsert: stdlib types (e.g. `i128::shr_assign`) can come from many
        // overloaded impls that hash to the same record ID. Last write wins —
        // they're functionally equivalent for the registry's purposes.
        block_on(async {
            let _: Option<ModuleRecord> = self
                .db
                .upsert((&table_owned, record_id.as_str()))
                .content(record)
                .await
                .map_err(|e| {
                    RegistryError::Parse(format!(
                        "Failed to store symbol '{}' in project '{}': {}",
                        path, project, e
                    ))
                })?;
            Ok(())
        })
    }

    /// Store a trait implementation in a module table
    pub fn store_impl(
        &self,
        table: &str,
        type_path: &str,
        trait_path: &str,
        impl_info: &ImplInfo,
    ) -> Result<(), RegistryError> {
        let record = ModuleRecord::Impl {
            type_path: type_path.to_string(),
            trait_path: trait_path.to_string(),
            impl_info: impl_info.clone(),
        };

        let table_owned = table.to_string();
        let record_id = format!(
            "impl:{}:{}",
            type_path.replace("::", "_"),
            trait_path.replace("::", "_")
        );

        block_on(async {
            let _: Option<ModuleRecord> = self
                .db
                .upsert((&table_owned, record_id.as_str()))
                .content(record)
                .await
                .map_err(|e| RegistryError::Parse(format!("Failed to store impl: {}", e)))?;
            Ok(())
        })
    }

    /// Store metadata for a module table
    pub fn store_meta(
        &self,
        table: &str,
        hash: &str,
        item_count: usize,
    ) -> Result<(), RegistryError> {
        let record = ModuleRecord::Meta {
            source_hash: hash.to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            item_count,
        };

        let table_owned = table.to_string();

        block_on(async {
            let _: Option<ModuleRecord> = self
                .db
                .upsert((&table_owned, "meta"))
                .content(record)
                .await
                .map_err(|e| RegistryError::Parse(format!("Failed to store metadata: {}", e)))?;
            Ok(())
        })
    }

    /// Store a re-export record that links to a symbol in another crate's table.
    pub fn store_reexport(
        &self,
        table: &str,
        path: &str,
        simple_name: &str,
        source_table: &str,
        source_id: &str,
    ) -> Result<(), RegistryError> {
        let record = ModuleRecord::Reexport {
            path: path.to_string(),
            simple_name: simple_name.to_string(),
            source_table: source_table.to_string(),
            source_id: source_id.to_string(),
        };

        let table_owned = table.to_string();
        let record_id = format!("reexport:{}", generate_record_id(path));

        block_on(async {
            let _: Option<ModuleRecord> = self
                .db
                .upsert((&table_owned, record_id.as_str()))
                .content(record)
                .await
                .map_err(|e| RegistryError::Parse(format!("Failed to store reexport: {}", e)))?;
            Ok(())
        })
    }

    /// Store a blanket impl record.
    pub fn store_blanket_impl(
        &self,
        table: &str,
        impl_trait: &str,
        bound_trait: &str,
    ) -> Result<(), RegistryError> {
        let record = ModuleRecord::BlanketImpl {
            impl_trait: impl_trait.to_string(),
            bound_trait: bound_trait.to_string(),
        };

        let table_owned = table.to_string();
        let record_id = format!(
            "blanket:{}:{}",
            generate_record_id(impl_trait),
            generate_record_id(bound_trait)
        );

        block_on(async {
            let _: Option<ModuleRecord> = self
                .db
                .upsert((&table_owned, record_id.as_str()))
                .content(record)
                .await
                .map_err(|e| {
                    RegistryError::Parse(format!("Failed to store blanket impl: {}", e))
                })?;
            Ok(())
        })
    }

    /// Get all blanket impls from a table.
    pub fn get_blanket_impls(&self, table: &str) -> Result<Vec<(String, String)>, RegistryError> {
        if let Some(cached) = self
            .cache
            .lock()
            .unwrap()
            .blanket_impls
            .get(table)
            .cloned()
        {
            return Ok(cached);
        }

        let table_owned = table.to_string();

        let records: Vec<ModuleRecord> = block_on(async {
            self.db
                .query("SELECT * FROM type::table($table) WHERE kind = 'BlanketImpl'")
                .bind(("table", table_owned))
                .await
                .map_err(|e| RegistryError::Parse(format!("Query error: {}", e)))?
                .take(0)
                .map_err(|e| RegistryError::Parse(format!("Failed to get blanket impls: {}", e)))
        })?;

        let mut results = Vec::new();
        for record in records {
            if let ModuleRecord::BlanketImpl {
                impl_trait,
                bound_trait,
            } = record
            {
                results.push((impl_trait, bound_trait));
            }
        }
        self.cache
            .lock()
            .unwrap()
            .blanket_impls
            .insert(table.to_string(), results.clone());
        Ok(results)
    }

    /// Get a symbol by its ID from a module table.
    /// Follows reexport links to resolve the actual symbol.
    #[allow(dead_code)] // Public API for external use
    pub fn get_symbol_by_id(
        &self,
        table: &str,
        id: &str,
    ) -> Result<Option<SymbolInfo>, RegistryError> {
        let table_owned = table.to_string();
        let record_id = format!("symbol:{}", id);

        let record: Option<ModuleRecord> = block_on(async {
            self.db
                .select((&table_owned, record_id.as_str()))
                .await
                .map_err(|e| RegistryError::Parse(format!("Failed to get symbol: {}", e)))
        })?;

        match record {
            Some(ModuleRecord::Symbol { symbol, .. }) => Ok(Some(symbol)),
            Some(ModuleRecord::Reexport {
                source_table,
                source_id,
                ..
            }) => {
                // Follow the link to the source table
                self.get_symbol_by_id(&source_table, &source_id)
            }
            _ => Ok(None),
        }
    }

    /// Get a symbol by path from a module table.
    /// Also checks reexports and follows links to the source table.
    pub fn get_symbol_by_path(
        &self,
        table: &str,
        path: &str,
    ) -> Result<Option<SymbolInfo>, RegistryError> {
        let cache_key = (table.to_string(), path.to_string());
        if let Some(cached) = self
            .cache
            .lock()
            .unwrap()
            .symbol_by_path
            .get(&cache_key)
            .cloned()
        {
            return Ok(cached);
        }

        let table_owned = table.to_string();
        let path_owned = path.to_string();

        let records: Vec<ModuleRecord> = block_on(async {
            self.db
                .query("SELECT * FROM type::table($table) WHERE (kind = 'Symbol' OR kind = 'Reexport') AND path = $path LIMIT 1")
                .bind(("table", table_owned))
                .bind(("path", path_owned))
                .await
                .map_err(|e| RegistryError::Parse(format!("Query error: {}", e)))?
                .take(0)
                .map_err(|e| RegistryError::Parse(format!("Failed to get result: {}", e)))
        })?;

        let mut result = None;
        for record in records {
            match record {
                ModuleRecord::Symbol { symbol, .. } => {
                    result = Some(symbol);
                    break;
                }
                ModuleRecord::Reexport {
                    source_table,
                    source_id,
                    ..
                } => {
                    result = self.get_symbol_by_id(&source_table, &source_id)?;
                    break;
                }
                _ => {}
            }
        }
        self.cache
            .lock()
            .unwrap()
            .symbol_by_path
            .insert(cache_key, result.clone());
        Ok(result)
    }

    /// Get symbols by simple name from a module table
    pub fn get_symbols_by_name(
        &self,
        table: &str,
        name: &str,
    ) -> Result<Vec<SymbolInfo>, RegistryError> {
        let cache_key = (table.to_string(), name.to_string());
        if let Some(cached) = self
            .cache
            .lock()
            .unwrap()
            .symbols_by_name
            .get(&cache_key)
            .cloned()
        {
            return Ok(cached);
        }

        let table_owned = table.to_string();
        let name_owned = name.to_string();

        let records: Vec<ModuleRecord> = block_on(async {
            self.db
                .query("SELECT * FROM type::table($table) WHERE (kind = 'Symbol' OR kind = 'Reexport') AND simple_name = $name")
                .bind(("table", table_owned))
                .bind(("name", name_owned))
                .await
                .map_err(|e| RegistryError::Parse(format!("Query error: {}", e)))?
                .take(0)
                .map_err(|e| RegistryError::Parse(format!("Failed to get result: {}", e)))
        })?;

        let mut results = Vec::new();
        for record in records {
            match record {
                ModuleRecord::Symbol { symbol, .. } => results.push(symbol),
                ModuleRecord::Reexport {
                    source_table,
                    source_id,
                    ..
                } => {
                    if let Ok(Some(symbol)) = self.get_symbol_by_id(&source_table, &source_id) {
                        results.push(symbol);
                    }
                }
                _ => {}
            }
        }
        self.cache
            .lock()
            .unwrap()
            .symbols_by_name
            .insert(cache_key, results.clone());
        Ok(results)
    }

    /// Get a trait implementation from a module table
    pub fn get_impl(
        &self,
        table: &str,
        type_path: &str,
        trait_path: &str,
    ) -> Result<Option<ImplInfo>, RegistryError> {
        let table_owned = table.to_string();
        let record_id = format!(
            "impl:{}:{}",
            type_path.replace("::", "_"),
            trait_path.replace("::", "_")
        );

        let record: Option<ModuleRecord> = block_on(async {
            self.db
                .select((&table_owned, record_id.as_str()))
                .await
                .map_err(|e| RegistryError::Parse(format!("Failed to get impl: {}", e)))
        })?;

        match record {
            Some(ModuleRecord::Impl { impl_info, .. }) => Ok(Some(impl_info)),
            _ => Ok(None),
        }
    }

    /// Check if a type implements a trait
    pub fn implements_trait(
        &self,
        table: &str,
        type_path: &str,
        trait_path: &str,
    ) -> Result<bool, RegistryError> {
        Ok(self.get_impl(table, type_path, trait_path)?.is_some())
    }

    /// Get all trait implementations for a type
    pub fn get_impls_for_type(
        &self,
        table: &str,
        type_path: &str,
    ) -> Result<Vec<(String, ImplInfo)>, RegistryError> {
        let cache_key = (table.to_string(), type_path.to_string());
        if let Some(cached) = self
            .cache
            .lock()
            .unwrap()
            .impls_for_type
            .get(&cache_key)
            .cloned()
        {
            return Ok(cached);
        }

        let table_owned = table.to_string();
        let type_path_owned = type_path.to_string();

        let records: Vec<ModuleRecord> = block_on(async {
            self.db
                .query("SELECT * FROM type::table($table) WHERE kind = 'Impl' AND type_path = $type_path")
                .bind(("table", table_owned))
                .bind(("type_path", type_path_owned))
                .await
                .map_err(|e| RegistryError::Parse(format!("Query error: {}", e)))?
                .take(0)
                .map_err(|e| RegistryError::Parse(format!("Failed to get result: {}", e)))
        })?;

        let mut results = Vec::new();
        for record in records {
            if let ModuleRecord::Impl {
                trait_path,
                impl_info,
                ..
            } = record
            {
                results.push((trait_path, impl_info));
            }
        }
        self.cache
            .lock()
            .unwrap()
            .impls_for_type
            .insert(cache_key, results.clone());
        Ok(results)
    }

    /// Get all symbols from a module table
    pub fn get_all_symbols(&self, table: &str) -> Result<Vec<(String, SymbolInfo)>, RegistryError> {
        let table_owned = table.to_string();

        let records: Vec<ModuleRecord> = block_on(async {
            self.db
                .query("SELECT * FROM type::table($table) WHERE kind = 'Symbol'")
                .bind(("table", table_owned))
                .await
                .map_err(|e| RegistryError::Parse(format!("Query error: {}", e)))?
                .take(0)
                .map_err(|e| RegistryError::Parse(format!("Failed to get symbols: {}", e)))
        })?;

        let mut results = Vec::new();
        for record in records {
            if let ModuleRecord::Symbol { path, symbol, .. } = record {
                results.push((path, symbol));
            }
        }
        Ok(results)
    }

    /// Get all trait implementations from a module table
    pub fn get_all_impls(
        &self,
        table: &str,
    ) -> Result<HashMap<(String, String), ImplInfo>, RegistryError> {
        let table_owned = table.to_string();

        let records: Vec<ModuleRecord> = block_on(async {
            self.db
                .query("SELECT * FROM type::table($table) WHERE kind = 'Impl'")
                .bind(("table", table_owned))
                .await
                .map_err(|e| RegistryError::Parse(format!("Query error: {}", e)))?
                .take(0)
                .map_err(|e| RegistryError::Parse(format!("Failed to get impls: {}", e)))
        })?;

        let mut results = HashMap::new();
        for record in records {
            if let ModuleRecord::Impl {
                type_path,
                trait_path,
                impl_info,
            } = record
            {
                results.insert((type_path, trait_path), impl_info);
            }
        }
        Ok(results)
    }

    /// Get symbol count for a module table
    pub fn symbol_count(&self, table: &str) -> Result<usize, RegistryError> {
        let table_owned = table.to_string();

        // Use Resource to get native Value since serde_json::Value doesn't work with SurrealDB 3.0
        let mut result = block_on(async {
            self.db
                .query("SELECT count() FROM type::table($table) WHERE kind = 'Symbol' GROUP ALL")
                .bind(("table", table_owned))
                .await
                .map_err(|e| RegistryError::Parse(format!("Query error: {}", e)))
        })?;

        // Extract count from the query response
        let count: Option<CountResult> = result
            .take(0)
            .map_err(|e| RegistryError::Parse(format!("Failed to get count: {}", e)))?;

        Ok(count.map(|c| c.count).unwrap_or(0))
    }

    /// Check if a module table is empty.
    /// Returns true if the table is empty or if the query fails (stale data).
    pub fn is_empty(&self, table: &str) -> Result<bool, RegistryError> {
        match self.symbol_count(table) {
            Ok(count) => Ok(count == 0),
            Err(_) => {
                // Stale or incompatible data — treat as empty so it gets rebuilt
                let _ = self.clear_module(table);
                Ok(true)
            }
        }
    }

    /// Find a method on a type by path lookup or trait resolution.
    ///
    /// First tries direct path lookup (e.g., `std::vec::Vec::push`),
    /// then falls back to checking trait implementations for the method.
    /// Returns the method's SymbolInfo if found.
    pub fn find_method(
        &self,
        table: &str,
        type_path: &str,
        method_name: &str,
    ) -> Result<Option<SymbolInfo>, RegistryError> {
        let cache_key = (
            table.to_string(),
            type_path.to_string(),
            method_name.to_string(),
        );
        if let Some(cached) = self
            .cache
            .lock()
            .unwrap()
            .find_method
            .get(&cache_key)
            .cloned()
        {
            return Ok(cached);
        }
        let result = self.find_method_uncached(table, type_path, method_name)?;
        self.cache
            .lock()
            .unwrap()
            .find_method
            .insert(cache_key, result.clone());
        Ok(result)
    }

    fn find_method_uncached(
        &self,
        table: &str,
        type_path: &str,
        method_name: &str,
    ) -> Result<Option<SymbolInfo>, RegistryError> {
        // First, try direct path lookup: type_path::method_name
        let method_path = format!("{}::{}", type_path, method_name);
        if let Some(method) = self.get_symbol_by_path(table, &method_path)?
            && matches!(method, SymbolInfo::Function { .. })
        {
            return Ok(Some(method));
        }

        // Check concrete trait implementations for this type
        let impls = self.get_impls_for_type(table, type_path)?;
        for (trait_path, _impl_info) in &impls {
            if let Some(sym) =
                self.find_method_in_trait(table, type_path, trait_path, method_name)?
            {
                return Ok(Some(sym));
            }
        }

        // Check blanket impls: if this type implements a bound trait,
        // it gets the blanket trait's methods too.
        // Real rustdoc uses simple trait names (e.g. "Display", "ToString")
        // in both impl traits and blanket bounds, so we match by simple name.
        let blankets = self.get_blanket_impls(table)?;
        let impl_trait_simples: Vec<&str> =
            impls.iter().map(|(tp, _)| trait_simple_name(tp)).collect();
        for (impl_trait, bound_trait) in &blankets {
            let bound_simple = trait_simple_name(bound_trait);
            let has_bound = impl_trait_simples.iter().any(|t| *t == bound_simple)
                || self
                    .implements_trait(table, type_path, bound_trait)
                    .unwrap_or(false);
            if has_bound
                && let Some(sym) =
                    self.find_method_in_trait(table, type_path, impl_trait, method_name)?
            {
                return Ok(Some(sym));
            }
        }

        Ok(None)
    }

    /// Look up a method in a trait's method_signatures.
    fn find_method_in_trait(
        &self,
        table: &str,
        type_path: &str,
        trait_path: &str,
        method_name: &str,
    ) -> Result<Option<SymbolInfo>, RegistryError> {
        if let Some(SymbolInfo::Trait {
            method_signatures, ..
        }) = self.get_symbol_by_path(table, trait_path)?
            && let Some(sig) = method_signatures.get(method_name)
        {
            return Ok(Some(SymbolInfo::Function {
                name: method_name.to_string(),
                signature: sig.clone(),
                generics: vec![],
                owner_type: Some(type_path.to_string()),
                param_patterns: vec![],
                is_async: false,
            }));
        }
        Ok(None)
    }

    /// Find a method across all standard library tables (std, core).
    pub fn find_method_in_stdlib(
        &self,
        type_path: &str,
        method_name: &str,
    ) -> Result<Option<SymbolInfo>, RegistryError> {
        for table in &["std", "core"] {
            if let Some(symbol) = self.find_method(table, type_path, method_name)? {
                return Ok(Some(symbol));
            }
        }
        Ok(None)
    }

    /// Get a symbol by path, searching in multiple tables.
    #[allow(dead_code)] // Public API for external use
    pub fn get_symbol_by_path_any_table(
        &self,
        path: &str,
        tables: &[&str],
    ) -> Result<Option<SymbolInfo>, RegistryError> {
        for table in tables {
            if let Some(symbol) = self.get_symbol_by_path(table, path)? {
                return Ok(Some(symbol));
            }
        }
        Ok(None)
    }

    /// Get symbols by name, searching in multiple tables.
    #[allow(dead_code)] // Public API for external use
    pub fn get_symbols_by_name_any_table(
        &self,
        name: &str,
        tables: &[&str],
    ) -> Result<Vec<SymbolInfo>, RegistryError> {
        let mut results = Vec::new();
        for table in tables {
            results.extend(self.get_symbols_by_name(table, name)?);
        }
        Ok(results)
    }
}

/// Return the trailing path segment of a `::`-separated trait path.
///
/// Rustdoc emits trait paths as the source-level name (e.g. `Display` rather
/// than `core::fmt::Display`), so simple-name comparison is the lingua franca
/// for matching impls and blanket bounds across both core and std tables.
fn trait_simple_name(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or(path)
}

/// Calculate a hash for a file's contents
#[allow(dead_code)] // Used by module_needs_rebuild_from_file
fn generate_record_id(path: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

pub fn hash_file(path: &Path) -> Result<String, RegistryError> {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    use std::io::Read;

    let mut file = std::fs::File::open(path)?;
    let mut contents = Vec::new();
    file.read_to_end(&mut contents)?;

    let mut hasher = DefaultHasher::new();
    contents.hash(&mut hasher);
    Ok(format!("{:x}", hasher.finish()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::StructKind;

    #[test]
    fn test_project_name_derivation() {
        let path = Path::new("/home/user/projects/my-app");
        let name = RydshiftDb::project_name_from_path(path);
        assert!(name.starts_with("my-app_"));
    }

    #[test]
    #[ignore = "Requires tokio runtime - run with: cargo test -- --ignored"]
    fn test_db_operations() {
        let temp_dir = std::env::temp_dir().join("rydshift-test-db");
        let project_dir = std::env::temp_dir().join("test-project");
        let _ = std::fs::remove_dir_all(&temp_dir);

        let db = RydshiftDb::open(&temp_dir, &project_dir).expect("Failed to open database");

        // Store a test symbol in stdlib table
        let symbol = SymbolInfo::Struct {
            name: "TestStruct".to_string(),
            kind: StructKind::Unit,
            fields: vec![],
            generics: vec![],
            inherent_methods: HashMap::new(),
            implemented_traits: HashMap::new(),
        };

        db.store_symbol(
            "stdlib",
            "test_id",
            "test::TestStruct",
            "TestStruct",
            &symbol,
        )
        .expect("Failed to store symbol");

        // Retrieve by path
        let retrieved = db
            .get_symbol_by_path("stdlib", "test::TestStruct")
            .expect("Failed to query");
        assert!(retrieved.is_some());

        // Retrieve by name
        let by_name = db
            .get_symbols_by_name("stdlib", "TestStruct")
            .expect("Failed to query");
        assert_eq!(by_name.len(), 1);

        // Store and retrieve impl
        let impl_info = ImplInfo {
            trait_name: "Iterator".to_string(),
            generic_bindings: HashMap::new(),
            associated_types: HashMap::new(),
        };
        db.store_impl("stdlib", "Vec", "Iterator", &impl_info)
            .expect("Failed to store impl");

        let retrieved_impl = db
            .get_impl("stdlib", "Vec", "Iterator")
            .expect("Failed to query");
        assert!(retrieved_impl.is_some());

        // Cleanup
        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
