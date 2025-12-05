//! Context management for semantic analysis.
//!
//! This module provides arena-based scope management and context frames
//! for tracking function/loop state during analysis.

use std::collections::HashMap;
use std::sync::Arc;

use crate::registry::{ImplInfo, ModuleId, ResolvedType, SymbolId, SymbolInfo, SymbolTable};
use super::ResolvedItem;

// ============================================================================
// Scope System (Arena-based)
// ============================================================================

/// Index into the scope tree arena.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ScopeId(pub u32);

impl ScopeId {
    /// The root scope ID (always 0).
    pub const ROOT: ScopeId = ScopeId(0);
}

/// What kind of scope this is (useful for diagnostics and codegen).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeKind {
    /// Module-level scope (top of file).
    Module,
    /// Function body scope.
    Function,
    /// General block scope (`{ ... }`).
    Block,
    /// Loop body scope (`loop`, `while`, `for`).
    Loop,
    /// Impl block scope.
    Impl,
    /// Match arm scope.
    Match,
    /// Closure body scope.
    Closure,
}

/// A single scope in the scope tree.
#[derive(Debug, Clone)]
pub struct Scope {
    /// Parent scope (None only for the root scope).
    pub parent: Option<ScopeId>,
    /// Symbols defined in this scope (name -> SymbolId).
    pub symbols: HashMap<String, SymbolId>,
    /// Shadow counts for generating unique output names (e.g., x$1, x$2).
    pub shadow_counts: HashMap<String, u32>,
    /// What kind of scope this is.
    pub kind: ScopeKind,
}

impl Scope {
    /// Create a new scope with the given parent and kind.
    fn new(parent: Option<ScopeId>, kind: ScopeKind) -> Self {
        Self {
            parent,
            symbols: HashMap::new(),
            shadow_counts: HashMap::new(),
            kind,
        }
    }
}

/// Arena-based tree of scopes.
///
/// Scopes are stored in a Vec and referenced by `ScopeId`.
/// This avoids the clone-heavy `Box<Scope>` approach and allows
/// efficient parent traversal via indices.
#[derive(Debug)]
pub struct ScopeTree {
    scopes: Vec<Scope>,
}

impl ScopeTree {
    /// Create a new scope tree with a root module scope.
    pub fn new() -> Self {
        let root = Scope::new(None, ScopeKind::Module);
        Self { scopes: vec![root] }
    }

    /// Get a reference to a scope by ID.
    pub fn get(&self, id: ScopeId) -> &Scope {
        &self.scopes[id.0 as usize]
    }

    /// Get a mutable reference to a scope by ID.
    pub fn get_mut(&mut self, id: ScopeId) -> &mut Scope {
        &mut self.scopes[id.0 as usize]
    }

    /// Create a new child scope under the given parent.
    ///
    /// Inherits shadow counts from the parent so nested scopes
    /// continue the numbering sequence (x$1 in parent, x$2 in child).
    pub fn new_child(&mut self, parent: ScopeId, kind: ScopeKind) -> ScopeId {
        let parent_shadow_counts = self.get(parent).shadow_counts.clone();
        let id = ScopeId(self.scopes.len() as u32);
        let mut scope = Scope::new(Some(parent), kind);
        scope.shadow_counts = parent_shadow_counts;
        self.scopes.push(scope);
        id
    }

    /// Define a symbol in the given scope.
    ///
    /// If the name shadows a previous definition (in this scope or any parent),
    /// returns a renamed version (e.g., "x$1", "x$2").
    /// Otherwise returns the original name.
    pub fn define(&mut self, scope_id: ScopeId, name: String, id: SymbolId) -> String {
        // Check if this name already exists in current scope or any parent
        let is_shadowing = self.resolve_in_scope(scope_id, &name).is_some();

        let scope = self.get_mut(scope_id);
        let output_name = if is_shadowing {
            let count = scope.shadow_counts.entry(name.clone()).or_insert(0);
            *count += 1;
            format!("{}${}", name, count)
        } else {
            name.clone()
        };

        scope.symbols.insert(name, id);
        output_name
    }

    /// Resolve a name starting from the given scope, walking up parent chain.
    ///
    /// Also checks the generic context stack for generic type parameters.
    pub fn resolve(
        &self,
        scope_id: ScopeId,
        name: &str,
        generic_context: &[&HashMap<String, SymbolId>],
    ) -> Option<SymbolId> {
        // First check scope chain
        if let Some(id) = self.resolve_in_scope(scope_id, name) {
            return Some(id);
        }

        // Then check generic context (for type parameters like T, U)
        for generic_scope in generic_context.iter().rev() {
            if let Some(id) = generic_scope.get(name) {
                return Some(*id);
            }
        }

        None
    }

    /// Resolve a name in the given scope and its parents (without checking generics).
    pub fn resolve_in_scope(&self, scope_id: ScopeId, name: &str) -> Option<SymbolId> {
        let scope = self.get(scope_id);

        // Check current scope
        if let Some(id) = scope.symbols.get(name) {
            return Some(*id);
        }

        // Check parent scope recursively
        if let Some(parent_id) = scope.parent {
            return self.resolve_in_scope(parent_id, name);
        }

        None
    }

    /// Get the parent scope of a given scope.
    pub fn parent(&self, scope_id: ScopeId) -> Option<ScopeId> {
        self.get(scope_id).parent
    }
}

impl Default for ScopeTree {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Context Frames (bundled per-function/per-loop state)
// ============================================================================

/// Per-function context.
///
/// Bundles all the state that's relevant while analyzing a function body.
/// Includes return type, async/unsafe flags, generic parameters, and self type.
#[derive(Debug, Clone)]
pub struct FnContext {
    /// The expected return type of this function.
    pub return_type: ResolvedType,
    /// Whether this function is async.
    pub is_async: bool,
    /// Whether this function is in an unsafe block/fn.
    pub is_unsafe: bool,
    /// Generic type parameters in scope (name -> SymbolId).
    pub generics: HashMap<String, SymbolId>,
    /// The Self type when inside an impl block (e.g., "Calculator").
    pub self_type_name: Option<String>,
}

impl FnContext {
    /// Create a new function context.
    pub fn new(return_type: ResolvedType, is_async: bool, is_unsafe: bool) -> Self {
        Self {
            return_type,
            is_async,
            is_unsafe,
            generics: HashMap::new(),
            self_type_name: None,
        }
    }
}

/// Per-loop context.
///
/// Bundles the state relevant while analyzing a loop body.
#[derive(Debug, Clone)]
pub struct LoopContext {
    /// The expected type of `break` expressions (None if no typed break yet).
    pub break_type: Option<ResolvedType>,
    /// The loop label (e.g., 'outer in `'outer: loop { ... }`).
    pub label: Option<String>,
}

impl LoopContext {
    /// Create a new loop context.
    pub fn new(break_type: Option<ResolvedType>, label: Option<String>) -> Self {
        Self { break_type, label }
    }
}

// ============================================================================
// Module Context (per-file state)
// ============================================================================

/// Context for a single module/file being analyzed.
///
/// Contains the scope tree, symbol table, and resolved items for one file.
/// This is the unified module representation used by both the semantic analyzer
/// and the code generator.
#[derive(Debug)]
pub struct ModuleContext {
    /// Unique identifier for this module.
    pub id: ModuleId,
    /// The scope tree for this module.
    pub scope_tree: ScopeTree,
    /// All symbols defined in this module.
    pub symbol_table: SymbolTable,
    /// Resolved top-level items (functions, structs, enums, etc.).
    pub items: Vec<ResolvedItem>,
    /// Resolved imports (use statements).
    pub imports: Vec<ResolvedImport>,
    /// The module's path from the crate root (e.g., ["crate", "utils", "helpers"]).
    pub path: Vec<String>,
    /// The module's simple name (last segment of path).
    pub name: String,
}

impl ModuleContext {
    /// Create a new module context with a specific path.
    pub fn with_path(id: ModuleId, path: Vec<String>) -> Self {
        let name = path.last().cloned().unwrap_or_else(|| "crate".to_string());
        Self {
            id,
            scope_tree: ScopeTree::new(),
            symbol_table: SymbolTable::new(),
            items: Vec::new(),
            imports: Vec::new(),
            path,
            name,
        }
    }
}

/// A resolved import from a `use` statement.
#[derive(Debug, Clone)]
pub struct ResolvedImport {
    /// The local name (what it's imported as).
    pub local_name: String,
    /// The full path of the imported item.
    pub path: Vec<String>,
    /// The resolved symbol ID (if resolved within the project).
    pub symbol_id: Option<SymbolId>,
    /// Whether this is a glob import (`use foo::*`).
    pub is_glob: bool,
}

// ============================================================================
// Project Context (cross-file state)
// ============================================================================

/// Global compilation context for multi-file projects.
///
/// This is the top-level context that coordinates analysis across multiple files.
/// It holds a map of all modules, global symbols (crate roots, externs), and the
/// database connection for external type resolution (std, core, external crates).
#[derive(Default)]
pub struct ProjectContext {
    /// All modules in the project, keyed by their path (e.g., "crate::utils::helpers").
    pub modules: HashMap<String, ModuleContext>,
    /// Global symbols visible across all modules (crate roots, externs).
    pub global_symbols: HashMap<String, SymbolId>,
    /// Module discovery order (for deterministic iteration).
    pub module_order: Vec<String>,
    /// SurrealDB-backed symbol storage for external crates.
    pub db: Option<Arc<crate::registry::RydshiftDb>>,
    /// External trait implementations from database, keyed by (type_path, trait_path).
    pub external_impls: HashMap<(String, String), ImplInfo>,
}

// Manual Debug implementation since Arc<RydshiftDb> may not impl Debug
impl std::fmt::Debug for ProjectContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProjectContext")
            .field("modules", &self.modules)
            .field("global_symbols", &self.global_symbols)
            .field("module_order", &self.module_order)
            .field("db", &self.db.as_ref().map(|_| "RydshiftDb"))
            .field("external_impls", &self.external_impls.len())
            .finish()
    }
}

impl ProjectContext {
    /// Create a new project context.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a module to the project.
    pub fn add_module(&mut self, id: ModuleId, path: Vec<String>) -> &mut ModuleContext {
        let path_str = path.join("::");
        self.module_order.push(path_str.clone());
        self.modules
            .entry(path_str.clone())
            .or_insert_with(|| ModuleContext::with_path(id, path));
        self.modules.get_mut(&path_str).unwrap()
    }

    /// Get a module by its path.
    pub fn get_module(&self, path: &str) -> Option<&ModuleContext> {
        self.modules.get(path)
    }

    /// Get a mutable module by its path.
    pub fn get_module_mut(&mut self, path: &str) -> Option<&mut ModuleContext> {
        self.modules.get_mut(path)
    }

    /// Iterate over all modules in discovery order.
    pub fn modules_in_order(&self) -> impl Iterator<Item = (&str, &ModuleContext)> {
        self.module_order
            .iter()
            .filter_map(move |path| self.modules.get(path).map(|m| (path.as_str(), m)))
    }

    /// Register a global symbol (e.g., crate root, extern crate).
    pub fn register_global(&mut self, name: String, id: SymbolId) {
        self.global_symbols.insert(name, id);
    }

    /// Resolve a global symbol.
    pub fn resolve_global(&self, name: &str) -> Option<SymbolId> {
        self.global_symbols.get(name).copied()
    }

    /// Resolve a path across modules.
    ///
    /// This looks up a path like "crate::utils::helpers::MyStruct" across
    /// the module hierarchy.
    pub fn resolve_path(&self, path: &[String]) -> Option<SymbolId> {
        if path.is_empty() {
            return None;
        }

        // Check if it's a global symbol first
        if path.len() == 1
            && let Some(id) = self.global_symbols.get(&path[0])
        {
            return Some(*id);
        }

        // Try to find the module containing this path
        // Walk from the longest possible module path down to find the module
        for i in (1..=path.len()).rev() {
            let module_path = path[..i].join("::");
            if let Some(module) = self.modules.get(&module_path) {
                // Found the module, now look up the remaining path
                let remaining = &path[i..];
                if remaining.is_empty() {
                    // The path IS the module - modules aren't symbols directly
                    // but we could return a special symbol if needed
                    return None;
                }

                // Look up the first remaining segment in the module's symbol table
                if remaining.len() == 1 {
                    let name = &remaining[0];
                    // Search for this name in the module's scope
                    return module.scope_tree.resolve_in_scope(ScopeId::ROOT, name);
                }
            }
        }

        None
    }

    /// Load a crate from the database into the module hierarchy.
    ///
    /// This retrieves all symbols and impls for a crate (e.g., "std", "core")
    /// from the database and adds them to the project's module hierarchy.
    pub fn load_crate(&mut self, crate_name: &str) -> Result<(), crate::registry::RegistryError> {
        // Clone the db Arc to avoid borrowing self
        let db = self.db.clone().ok_or_else(|| {
            crate::registry::RegistryError::Parse("Database not initialized".to_string())
        })?;

        // Get all symbols from the crate
        let symbols = db.get_all_symbols(crate_name)?;

        // Get all impls before we start mutating self
        let impls = db.get_all_impls(crate_name)?;

        // Now we can mutate self
        for (path, symbol) in symbols {
            self.insert_symbol_at_path(&path, symbol);
        }

        // Load trait implementations
        self.load_impls_from_db(impls);

        Ok(())
    }

    /// Insert a symbol at the given path, creating modules as needed.
    fn insert_symbol_at_path(&mut self, path: &str, symbol: SymbolInfo) {
        let parts: Vec<&str> = path.split("::").collect();
        if parts.is_empty() {
            return;
        }

        // Get the module path (all but last segment) and the symbol name
        let (module_parts, symbol_name): (Vec<&str>, &str) = if parts.len() == 1 {
            // Top-level symbol in crate root
            (vec![parts[0]], parts[0])
        } else {
            (parts[..parts.len() - 1].to_vec(), parts[parts.len() - 1])
        };

        let module_path_str = module_parts.join("::");

        // Pre-compute values needed for module creation to avoid borrow issues
        let next_id = ModuleId(self.modules.len());
        let module_path_vec: Vec<String> = module_parts.iter().map(|s| s.to_string()).collect();

        // Check if we need to add to module_order (before mutating modules)
        let is_new = !self.modules.contains_key(&module_path_str);
        if is_new {
            self.module_order.push(module_path_str.clone());
        }

        // Get or create the module
        let module = self
            .modules
            .entry(module_path_str)
            .or_insert_with(|| ModuleContext::with_path(next_id, module_path_vec));

        // Add the symbol to the module's symbol table
        let symbol_id = module.symbol_table.add(symbol);

        // Define it in the module's root scope
        module
            .scope_tree
            .define(ScopeId::ROOT, symbol_name.to_string(), symbol_id);
    }

    /// Load trait implementations from database records.
    fn load_impls_from_db(&mut self, impls: HashMap<(String, String), ImplInfo>) {
        self.external_impls.extend(impls);
    }

    /// Check if an external type implements a trait.
    pub fn external_type_implements_trait(&self, type_path: &str, trait_path: &str) -> bool {
        self.external_impls
            .contains_key(&(type_path.to_string(), trait_path.to_string()))
    }

    /// Get external trait implementation info.
    pub fn get_external_impl(&self, type_path: &str, trait_path: &str) -> Option<&ImplInfo> {
        self.external_impls
            .get(&(type_path.to_string(), trait_path.to_string()))
    }

    /// Get all external implementations for a type.
    #[allow(dead_code)] // Public API for external use
    pub fn get_external_impls_for_type(&self, type_path: &str) -> Vec<(&String, &ImplInfo)> {
        self.external_impls
            .iter()
            .filter(|((tp, _), _)| tp == type_path)
            .map(|((_, trait_path), impl_info)| (trait_path, impl_info))
            .collect()
    }
}

// ============================================================================
// Parsed Module (for project analysis input)
// ============================================================================

/// A parsed module ready for semantic analysis.
///
/// This represents the output of parsing a Rust source file,
/// before semantic analysis has been performed.
pub struct ParsedModule {
    /// The file path (for error reporting).
    pub file_path: std::path::PathBuf,
    /// The parsed AST.
    pub ast: syn::File,
    /// The module's path from the crate root (e.g., ["crate", "utils"]).
    pub path: Vec<String>,
}

impl ParsedModule {
    /// Create a new parsed module.
    pub fn new(file_path: std::path::PathBuf, ast: syn::File, path: Vec<String>) -> Self {
        Self {
            file_path,
            ast,
            path,
        }
    }
}
