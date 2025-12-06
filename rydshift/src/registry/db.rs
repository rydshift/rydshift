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
use std::sync::OnceLock;
use tokio::runtime::Runtime;

/// Get or create a shared tokio runtime for blocking on async operations
fn get_runtime() -> &'static Runtime {
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| {
        Runtime::new().expect("Failed to create tokio runtime")
    })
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

/// Central SurrealDB client for rydshift
pub struct RydshiftDb {
    db: Arc<Surreal<Db>>,
    project_name: String,
}

/// Record types stored in module tables
#[derive(Debug, Clone, Serialize, Deserialize)]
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

        Ok(Self {
            db: Arc::new(db),
            project_name,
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

    /// Check if a module table needs rebuild based on hash
    pub fn module_needs_rebuild(&self, table: &str, new_hash: &str) -> Result<bool, RegistryError> {
        let table_owned = table.to_string();
        let record: Option<serde_json::Value> = block_on(async {
            self.db.select((&table_owned, "meta")).await.map_err(|e| {
                RegistryError::Parse(format!(
                    "Failed to read metadata for project '{}': {}",
                    self.project_name, e
                ))
            })
        })?;

        match record {
            Some(value) => {
                let record: ModuleRecord = serde_json::from_value(value)
                    .map_err(|e| RegistryError::Parse(format!("Deserialization error: {}", e)))?;
                match record {
                    ModuleRecord::Meta { source_hash, .. } => Ok(source_hash != new_hash),
                    _ => Ok(true),
                }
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
        block_on(async {
            // We don't need to parse the results, just delete everything
            let _: Vec<surrealdb::Value> = self
                .db
                .delete(&table_owned)
                .await
                .map_err(|e| RegistryError::Parse(format!("Failed to clear table: {}", e)))?;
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

        // Serialize to JSON first to avoid SurrealDB's issues with tagged enums
        let json_value = serde_json::to_value(&record)
            .map_err(|e| RegistryError::Parse(format!("Serialization error: {}", e)))?;

        let table_owned = table.to_string();
        let record_id = format!("symbol:{}", id);
        let project = self.project_name().to_string();

        block_on(async {
            let _: Option<serde_json::Value> = self
                .db
                .create((&table_owned, &record_id))
                .content(json_value)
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

        // Serialize to JSON first to avoid SurrealDB's issues with tagged enums
        let json_value = serde_json::to_value(&record)
            .map_err(|e| RegistryError::Parse(format!("Serialization error: {}", e)))?;

        let table_owned = table.to_string();
        // Escape colons in paths for record ID
        let record_id = format!(
            "impl:{}:{}",
            type_path.replace("::", "_"),
            trait_path.replace("::", "_")
        );

        block_on(async {
            let _: Option<serde_json::Value> = self
                .db
                .create((&table_owned, &record_id))
                .content(json_value)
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

        // Serialize to JSON first to avoid SurrealDB's issues with tagged enums
        let json_value = serde_json::to_value(&record)
            .map_err(|e| RegistryError::Parse(format!("Serialization error: {}", e)))?;

        let table_owned = table.to_string();

        block_on(async {
            let _: Option<serde_json::Value> = self
                .db
                .create((&table_owned, "meta"))
                .content(json_value)
                .await
                .map_err(|e| RegistryError::Parse(format!("Failed to store metadata: {}", e)))?;
            Ok(())
        })
    }

    /// Get a symbol by its ID from a module table
    #[allow(dead_code)] // Public API for external use
    pub fn get_symbol_by_id(
        &self,
        table: &str,
        id: &str,
    ) -> Result<Option<SymbolInfo>, RegistryError> {
        let table_owned = table.to_string();
        let record_id = format!("symbol:{}", id);

        let record: Option<serde_json::Value> = block_on(async {
            self.db
                .select((&table_owned, &record_id))
                .await
                .map_err(|e| RegistryError::Parse(format!("Failed to get symbol: {}", e)))
        })?;

        match record {
            Some(value) => {
                let record: ModuleRecord = serde_json::from_value(value)
                    .map_err(|e| RegistryError::Parse(format!("Deserialization error: {}", e)))?;
                match record {
                    ModuleRecord::Symbol { symbol, .. } => Ok(Some(symbol)),
                    _ => Ok(None),
                }
            }
            None => Ok(None),
        }
    }

    /// Get a symbol by path from a module table
    pub fn get_symbol_by_path(
        &self,
        table: &str,
        path: &str,
    ) -> Result<Option<SymbolInfo>, RegistryError> {
        let table_owned = table.to_string();
        let path_owned = path.to_string();

        let records: Vec<serde_json::Value> = block_on(async {
            self.db
                .query("SELECT * FROM type::table($table) WHERE kind = 'Symbol' AND path = $path LIMIT 1")
                .bind(("table", table_owned))
                .bind(("path", path_owned))
                .await
                .map_err(|e| RegistryError::Parse(format!("Query error: {}", e)))?
                .take(0)
                .map_err(|e| RegistryError::Parse(format!("Failed to get result: {}", e)))
        })?;

        if let Some(value) = records.into_iter().next() {
            let record: ModuleRecord = serde_json::from_value(value)
                .map_err(|e| RegistryError::Parse(format!("Deserialization error: {}", e)))?;
            match record {
                ModuleRecord::Symbol { symbol, .. } => return Ok(Some(symbol)),
                _ => {}
            }
        }
        Ok(None)
    }

    /// Get symbols by simple name from a module table
    pub fn get_symbols_by_name(
        &self,
        table: &str,
        name: &str,
    ) -> Result<Vec<SymbolInfo>, RegistryError> {
        let table_owned = table.to_string();
        let name_owned = name.to_string();

        let records: Vec<serde_json::Value> = block_on(async {
            self.db
                .query("SELECT * FROM type::table($table) WHERE kind = 'Symbol' AND simple_name = $name")
                .bind(("table", table_owned))
                .bind(("name", name_owned))
                .await
                .map_err(|e| RegistryError::Parse(format!("Query error: {}", e)))?
                .take(0)
                .map_err(|e| RegistryError::Parse(format!("Failed to get result: {}", e)))
        })?;

        let mut results = Vec::new();
        for value in records {
            if let Ok(record) = serde_json::from_value::<ModuleRecord>(value) {
                if let ModuleRecord::Symbol { symbol, .. } = record {
                    results.push(symbol);
                }
            }
        }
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

        let record: Option<serde_json::Value> = block_on(async {
            self.db
                .select((&table_owned, &record_id))
                .await
                .map_err(|e| RegistryError::Parse(format!("Failed to get impl: {}", e)))
        })?;

        match record {
            Some(value) => {
                let record: ModuleRecord = serde_json::from_value(value)
                    .map_err(|e| RegistryError::Parse(format!("Deserialization error: {}", e)))?;
                match record {
                    ModuleRecord::Impl { impl_info, .. } => Ok(Some(impl_info)),
                    _ => Ok(None),
                }
            }
            None => Ok(None),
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
        let table_owned = table.to_string();
        let type_path_owned = type_path.to_string();

        let records: Vec<serde_json::Value> = block_on(async {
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
        for value in records {
            if let Ok(record) = serde_json::from_value::<ModuleRecord>(value) {
                if let ModuleRecord::Impl {
                    trait_path,
                    impl_info,
                    ..
                } = record
                {
                    results.push((trait_path, impl_info));
                }
            }
        }
        Ok(results)
    }

    /// Get all symbols from a module table
    pub fn get_all_symbols(&self, table: &str) -> Result<Vec<(String, SymbolInfo)>, RegistryError> {
        let table_owned = table.to_string();

        let records: Vec<serde_json::Value> = block_on(async {
            self.db
                .query("SELECT * FROM type::table($table) WHERE kind = 'Symbol'")
                .bind(("table", table_owned))
                .await
                .map_err(|e| RegistryError::Parse(format!("Query error: {}", e)))?
                .take(0)
                .map_err(|e| RegistryError::Parse(format!("Failed to get symbols: {}", e)))
        })?;

        let mut results = Vec::new();
        for value in records {
            if let Ok(record) = serde_json::from_value::<ModuleRecord>(value) {
                if let ModuleRecord::Symbol { path, symbol, .. } = record {
                    results.push((path, symbol));
                }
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

        let records: Vec<serde_json::Value> = block_on(async {
            self.db
                .query("SELECT * FROM type::table($table) WHERE kind = 'Impl'")
                .bind(("table", table_owned))
                .await
                .map_err(|e| RegistryError::Parse(format!("Query error: {}", e)))?
                .take(0)
                .map_err(|e| RegistryError::Parse(format!("Failed to get impls: {}", e)))
        })?;

        let mut results = HashMap::new();
        for value in records {
            if let Ok(record) = serde_json::from_value::<ModuleRecord>(value) {
                if let ModuleRecord::Impl {
                    type_path,
                    trait_path,
                    impl_info,
                } = record
                {
                    results.insert((type_path, trait_path), impl_info);
                }
            }
        }
        Ok(results)
    }

    /// Get symbol count for a module table
    pub fn symbol_count(&self, table: &str) -> Result<usize, RegistryError> {
        let table_owned = table.to_string();

        let count: Vec<serde_json::Value> = block_on(async {
            self.db
                .query("SELECT count() FROM type::table($table) WHERE kind = 'Symbol' GROUP ALL")
                .bind(("table", table_owned))
                .await
                .map_err(|e| RegistryError::Parse(format!("Query error: {}", e)))?
                .take(0)
                .map_err(|e| RegistryError::Parse(format!("Failed to get count: {}", e)))
        })?;

        if let Some(first) = count.first()
            && let Some(c) = first.get("count")
        {
            return Ok(c.as_u64().unwrap_or(0) as usize);
        }
        Ok(0)
    }

    /// Check if a module table is empty
    pub fn is_empty(&self, table: &str) -> Result<bool, RegistryError> {
        Ok(self.symbol_count(table)? == 0)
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
        // First, try direct path lookup: type_path::method_name
        let method_path = format!("{}::{}", type_path, method_name);
        if let Some(method) = self.get_symbol_by_path(table, &method_path)?
            && matches!(method, SymbolInfo::Function { .. })
        {
            return Ok(Some(method));
        }

        // Check trait implementations for this type and look up method in trait
        let impls = self.get_impls_for_type(table, type_path)?;
        for (trait_path, _impl_info) in impls {
            // Look up the trait to find the method signature
            if let Some(SymbolInfo::Trait {
                method_signatures, ..
            }) = self.get_symbol_by_path(table, &trait_path)?
                && let Some(sig) = method_signatures.get(method_name)
            {
                // Construct a Function symbol from the trait method signature
                return Ok(Some(SymbolInfo::Function {
                    name: method_name.to_string(),
                    signature: sig.clone(),
                    generics: vec![],
                    owner_type: Some(type_path.to_string()),
                    param_patterns: vec![],
                }));
            }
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

/// Calculate a hash for a file's contents
#[allow(dead_code)] // Used by module_needs_rebuild_from_file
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
