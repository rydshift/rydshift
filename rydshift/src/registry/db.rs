//! Central SurrealDB client for rydshift.
//!
//! Architecture:
//! - Namespace: `rydshift`
//! - Database: per-project (based on project path)
//! - Tables: one per module (e.g., `stdlib`, `mymodule`, etc.)
//!
//! Each table contains all data for that module: items, impls, and metadata.
//! Record IDs use prefixes to distinguish types (see `ModuleRecord::record_key`):
//! - `symbol:{id}` - Type/function definitions
//! - `impl:{type}:{trait}` - Trait implementations
//! - `blanket:{impl_trait}:{bound_trait}` - Blanket implementations
//! - `reexport:{id}` - Re-exports linking to another crate's table
//! - `meta` - Table metadata (hash, timestamp)

use super::RegistryError;
use crate::registry::{ImplInfo, SymbolInfo};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use surrealdb::Surreal;
use surrealdb::engine::local::{Db, SurrealKv};
use tokio::runtime::Runtime;
// `Value` is referenced unqualified by the `SurrealValue` derive's tagged-enum code.
use surrealdb_types::{RecordId, SurrealValue, Value};

/// Records per INSERT statement when replacing a module table.
const BULK_INSERT_CHUNK: usize = 1000;

/// Upper bound on waiting for the store to flush and release its lock in `RydshiftDb::close`.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(30);
const CLOSE_POLL_INTERVAL: Duration = Duration::from_millis(5);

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
    /// Owned so the engine's background tasks stop with this database, not at process exit.
    runtime: Runtime,
    db: Surreal<Db>,
    /// SurrealKV directory; its `LOCK` file is held until the store has closed.
    path: PathBuf,
    cache: Mutex<ReadCache>,
}

/// Record types stored in module tables. Queries filter on the `kind` tag.
#[derive(Debug, Clone, SurrealValue)]
#[surreal(tag = "kind")]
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

impl ModuleRecord {
    /// The record key within its table. Records with equal keys replace each other.
    fn record_key(&self) -> String {
        match self {
            Self::Symbol { path, .. } => symbol_record_key(&generate_record_id(path)),
            Self::Impl {
                type_path,
                trait_path,
                ..
            } => format!(
                "impl:{}:{}",
                type_path.replace("::", "_"),
                trait_path.replace("::", "_")
            ),
            Self::BlanketImpl {
                impl_trait,
                bound_trait,
            } => format!(
                "blanket:{}:{}",
                generate_record_id(impl_trait),
                generate_record_id(bound_trait)
            ),
            Self::Reexport { path, .. } => format!("reexport:{}", generate_record_id(path)),
            Self::Meta { .. } => "meta".to_string(),
        }
    }
}

/// Key of the symbol record whose path hashes to `id` (see `generate_record_id`).
fn symbol_record_key(id: &str) -> String {
    format!("symbol:{id}")
}

/// A module record with its explicit record id, as written by bulk inserts.
#[derive(SurrealValue)]
struct StoredRecord {
    id: RecordId,
    #[surreal(flatten)]
    record: ModuleRecord,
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

        let runtime = Runtime::new()?;
        let db: Surreal<Db> = runtime.block_on(async {
            Surreal::new::<SurrealKv>(db_path.to_string_lossy().as_ref())
                .await
                .map_err(|e| RegistryError::Parse(format!("Failed to open SurrealDB: {}", e)))
        })?;

        runtime.block_on(async {
            db.use_ns("rydshift")
                .use_db(&project_name)
                .await
                .map_err(|e| RegistryError::Parse(format!("Failed to use namespace/db: {}", e)))
        })?;

        // Index the stdlib tables so name/path/type lookups don't table-scan 50K+ records.
        let index_statements: String = ["std", "core"]
            .iter()
            .flat_map(|table| {
                ["simple_name", "path", "type_path", "kind"].map(|field| {
                    format!("DEFINE INDEX IF NOT EXISTS {table}_{field} ON TABLE {table} FIELDS {field};")
                })
            })
            .collect();
        runtime.block_on(async {
            db.query(index_statements)
                .await
                .map_err(|error| {
                    RegistryError::Parse(format!("Failed to define indexes: {error}"))
                })?
                .check()
                .map_err(|error| RegistryError::Parse(format!("Failed to define indexes: {error}")))
        })?;

        Ok(Self {
            runtime,
            db,
            path: db_path.to_path_buf(),
            cache: Mutex::new(ReadCache::default()),
        })
    }

    /// Close the database. The SDK has no close call: dropping the last handle ends its
    /// router task, which shuts the store down in the background. SurrealKV flushes its
    /// memtable and releases its `LOCK` file last, so once that lock can be taken the next
    /// open reads sstables instead of replaying the whole write-ahead log.
    pub fn close(self) -> Result<(), RegistryError> {
        let lock_file = std::fs::File::open(self.path.join("LOCK"))?;
        drop(self.db);
        let deadline = Instant::now() + CLOSE_TIMEOUT;
        loop {
            match lock_file.try_lock() {
                Ok(()) => return Ok(()),
                Err(std::fs::TryLockError::WouldBlock) => {}
                Err(std::fs::TryLockError::Error(error)) => return Err(error.into()),
            }
            if Instant::now() >= deadline {
                return Err(RegistryError::Parse(format!(
                    "database still shutting down after {CLOSE_TIMEOUT:?}"
                )));
            }
            std::thread::sleep(CLOSE_POLL_INTERVAL);
        }
    }

    /// Open with the default db path
    pub fn open_default(project_path: &Path) -> Result<Self, RegistryError> {
        Self::open(&Self::default_db_path(), project_path)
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
        let record: Option<ModuleRecord> = match self
            .runtime
            .block_on(async { self.db.select((&table_owned, "meta")).await })
        {
            Ok(record) => record,
            Err(error) => {
                // Unreadable meta means stale data from an older schema: rebuild rather than fail.
                eprintln!("Note: rebuilding registry table `{table}`: {error}");
                self.clear_module(table)?;
                return Ok(true);
            }
        };

        match record {
            Some(ModuleRecord::Meta { source_hash, .. }) => Ok(source_hash != new_hash),
            Some(_) => {
                self.clear_module(table)?;
                Ok(true)
            }
            None => Ok(true),
        }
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
        self.runtime.block_on(async {
            self.db
                .query("DELETE type::table($table) RETURN NONE")
                .bind(("table", table_owned))
                .await
                .map_err(|error| {
                    RegistryError::Parse(format!("Failed to clear `{table}`: {error}"))
                })?
                .check()
                .map_err(|error| {
                    RegistryError::Parse(format!("Failed to clear `{table}`: {error}"))
                })?;
            Ok(())
        })
    }

    /// Replace a module table's contents with `records`, then write its metadata.
    ///
    /// Records sharing a key keep the last one written: stdlib overloads such as
    /// `i128::shr_assign` hash to the same path. Metadata goes last, so a load that
    /// fails part way leaves no meta record and is rebuilt on the next run.
    pub fn replace_module(
        &self,
        table: &str,
        records: impl IntoIterator<Item = ModuleRecord>,
        source_hash: &str,
    ) -> Result<(), RegistryError> {
        self.clear_module(table)?;

        let mut by_key: HashMap<String, ModuleRecord> = HashMap::new();
        for record in records {
            by_key.insert(record.record_key(), record);
        }
        let item_count = by_key
            .values()
            .filter(|record| matches!(record, ModuleRecord::Symbol { .. }))
            .count();

        let mut pending = by_key
            .into_iter()
            .map(|(key, record)| StoredRecord {
                id: RecordId::new(table, key),
                record,
            })
            .peekable();
        while pending.peek().is_some() {
            let chunk: Vec<StoredRecord> = pending.by_ref().take(BULK_INSERT_CHUNK).collect();
            self.insert_records(table, chunk)?;
        }

        let meta = ModuleRecord::Meta {
            source_hash: source_hash.to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            item_count,
        };
        self.insert_records(
            table,
            vec![StoredRecord {
                id: RecordId::new(table, meta.record_key()),
                record: meta,
            }],
        )
    }

    /// Insert records into a table in one statement, surfacing statement errors.
    fn insert_records(&self, table: &str, records: Vec<StoredRecord>) -> Result<(), RegistryError> {
        let table_owned = table.to_string();
        self.runtime.block_on(async {
            self.db
                .query("INSERT INTO $table $records RETURN NONE")
                .bind(("table", table_owned))
                .bind(("records", records))
                .await
                .map_err(|error| {
                    RegistryError::Parse(format!("Insert into `{table}` failed: {error}"))
                })?
                .check()
                .map_err(|error| {
                    RegistryError::Parse(format!("Insert into `{table}` failed: {error}"))
                })?;
            Ok(())
        })
    }

    /// Get all blanket impls from a table.
    pub fn get_blanket_impls(&self, table: &str) -> Result<Vec<(String, String)>, RegistryError> {
        if let Some(cached) = self.cache.lock().unwrap().blanket_impls.get(table).cloned() {
            return Ok(cached);
        }

        let table_owned = table.to_string();

        let records: Vec<ModuleRecord> = self.runtime.block_on(async {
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
    pub fn get_symbol_by_id(
        &self,
        table: &str,
        id: &str,
    ) -> Result<Option<SymbolInfo>, RegistryError> {
        let table_owned = table.to_string();
        let record_id = symbol_record_key(id);

        let record: Option<ModuleRecord> = self.runtime.block_on(async {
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

        let records: Vec<ModuleRecord> = self.runtime.block_on(async {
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

        let records: Vec<ModuleRecord> = self.runtime.block_on(async {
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

        let record: Option<ModuleRecord> = self.runtime.block_on(async {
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

        let records: Vec<ModuleRecord> = self.runtime.block_on(async {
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
            let has_bound = impl_trait_simples.contains(&bound_simple)
                || self.implements_trait(table, type_path, bound_trait)?;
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
}

/// Return the trailing path segment of a `::`-separated trait path.
///
/// Rustdoc emits trait paths as the source-level name (e.g. `Display` rather
/// than `core::fmt::Display`), so simple-name comparison is the lingua franca
/// for matching impls and blanket bounds across both core and std tables.
fn trait_simple_name(path: &str) -> &str {
    path.rsplit("::").next().unwrap_or(path)
}

/// Derive a stable record ID from a symbol path.
pub(super) fn generate_record_id(path: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    format!("{:x}", hasher.finish())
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

    fn remove_test_db(dir: &Path) {
        match std::fs::remove_dir_all(dir) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => panic!("failed to remove {}: {error}", dir.display()),
        }
    }

    #[test]
    fn test_db_operations() {
        let temp_dir = std::env::temp_dir().join("rydshift-test-db");
        let project_dir = std::env::temp_dir().join("test-project");
        remove_test_db(&temp_dir);

        let db = RydshiftDb::open(&temp_dir, &project_dir).expect("Failed to open database");

        let symbol = SymbolInfo::Struct {
            name: "TestStruct".to_string(),
            kind: StructKind::Unit,
            fields: vec![],
            generics: vec![],
            inherent_methods: HashMap::new(),
            implemented_traits: HashMap::new(),
        };
        let impl_info = ImplInfo {
            trait_name: "Iterator".to_string(),
            generic_bindings: HashMap::new(),
            associated_types: HashMap::new(),
        };
        db.replace_module(
            "core",
            [
                ModuleRecord::Symbol {
                    path: "test::TestStruct".to_string(),
                    simple_name: "TestStruct".to_string(),
                    symbol,
                },
                ModuleRecord::Impl {
                    type_path: "Vec".to_string(),
                    trait_path: "Iterator".to_string(),
                    impl_info,
                },
            ],
            "core-hash",
        )
        .expect("Failed to replace core");
        db.replace_module(
            "std",
            [ModuleRecord::Reexport {
                path: "std::TestStruct".to_string(),
                simple_name: "TestStruct".to_string(),
                source_table: "core".to_string(),
                source_id: generate_record_id("test::TestStruct"),
            }],
            "std-hash",
        )
        .expect("Failed to replace std");

        assert!(
            db.get_symbol_by_path("core", "test::TestStruct")
                .expect("Failed to query")
                .is_some()
        );
        assert_eq!(
            db.get_symbols_by_name("core", "TestStruct")
                .expect("Failed to query")
                .len(),
            1
        );
        assert!(
            db.get_impl("core", "Vec", "Iterator")
                .expect("Failed to query")
                .is_some()
        );
        assert!(
            db.get_symbol_by_path("std", "std::TestStruct")
                .expect("Failed to query")
                .is_some(),
            "re-export should follow its link into the core table"
        );
        assert!(!db.module_needs_rebuild("core", "core-hash").expect("meta"));
        assert!(db.module_needs_rebuild("core", "other-hash").expect("meta"));

        db.close().expect("Failed to close database");
        let reopened = RydshiftDb::open(&temp_dir, &project_dir).expect("Failed to reopen");
        assert!(
            reopened
                .get_symbol_by_path("core", "test::TestStruct")
                .expect("Failed to query")
                .is_some(),
            "records must survive close and reopen"
        );
        reopened.close().expect("Failed to close reopened database");
        remove_test_db(&temp_dir);
    }
}
