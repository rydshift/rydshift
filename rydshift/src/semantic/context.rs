//! Context management for semantic analysis.
//!
//! This module provides arena-based scope management and context frames
//! for tracking function/loop state during analysis.

use std::collections::HashMap;
use std::sync::Arc;

use super::ResolvedItem;
use crate::registry::{ImplInfo, ModuleId, ResolvedType, SymbolId, SymbolInfo, SymbolTable};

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

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::{PrimitiveType, ResolvedType, SymbolId};

    // ------------------------------------------------------------------------
    // ScopeId Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_scope_id_root_constant() {
        assert_eq!(ScopeId::ROOT, ScopeId(0));
    }

    #[test]
    fn test_scope_id_equality() {
        let id1 = ScopeId(5);
        let id2 = ScopeId(5);
        let id3 = ScopeId(10);
        assert_eq!(id1, id2);
        assert_ne!(id1, id3);
    }

    #[test]
    fn test_scope_id_hash() {
        use std::collections::HashSet;
        let mut set = HashSet::new();
        set.insert(ScopeId(1));
        set.insert(ScopeId(2));
        set.insert(ScopeId(1)); // duplicate
        assert_eq!(set.len(), 2);
    }

    #[test]
    fn test_scope_id_copy() {
        let id1 = ScopeId(42);
        let id2 = id1; // Copy, not move
        assert_eq!(id1, id2);
    }

    // ------------------------------------------------------------------------
    // ScopeKind Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_scope_kind_module() {
        let kind = ScopeKind::Module;
        assert_eq!(kind, ScopeKind::Module);
    }

    #[test]
    fn test_scope_kind_function() {
        let kind = ScopeKind::Function;
        assert_eq!(kind, ScopeKind::Function);
    }

    #[test]
    fn test_scope_kind_block() {
        let kind = ScopeKind::Block;
        assert_eq!(kind, ScopeKind::Block);
    }

    #[test]
    fn test_scope_kind_loop() {
        let kind = ScopeKind::Loop;
        assert_eq!(kind, ScopeKind::Loop);
    }

    #[test]
    fn test_scope_kind_impl() {
        let kind = ScopeKind::Impl;
        assert_eq!(kind, ScopeKind::Impl);
    }

    #[test]
    fn test_scope_kind_match() {
        let kind = ScopeKind::Match;
        assert_eq!(kind, ScopeKind::Match);
    }

    #[test]
    fn test_scope_kind_closure() {
        let kind = ScopeKind::Closure;
        assert_eq!(kind, ScopeKind::Closure);
    }

    #[test]
    fn test_scope_kind_copy() {
        let kind1 = ScopeKind::Function;
        let kind2 = kind1; // Copy
        assert_eq!(kind1, kind2);
    }

    // ------------------------------------------------------------------------
    // Scope Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_scope_new_without_parent() {
        let scope = Scope::new(None, ScopeKind::Module);
        assert!(scope.parent.is_none());
        assert!(scope.symbols.is_empty());
        assert!(scope.shadow_counts.is_empty());
        assert_eq!(scope.kind, ScopeKind::Module);
    }

    #[test]
    fn test_scope_new_with_parent() {
        let scope = Scope::new(Some(ScopeId(0)), ScopeKind::Function);
        assert_eq!(scope.parent, Some(ScopeId(0)));
        assert_eq!(scope.kind, ScopeKind::Function);
    }

    // ------------------------------------------------------------------------
    // ScopeTree Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_scope_tree_new_has_root() {
        let tree = ScopeTree::new();
        let root = tree.get(ScopeId::ROOT);
        assert!(root.parent.is_none());
        assert_eq!(root.kind, ScopeKind::Module);
    }

    #[test]
    fn test_scope_tree_default_equals_new() {
        let tree1 = ScopeTree::new();
        let tree2 = ScopeTree::default();
        // Both should have exactly one scope (root)
        assert_eq!(tree1.scopes.len(), tree2.scopes.len());
    }

    #[test]
    fn test_scope_tree_new_child_creates_scope() {
        let mut tree = ScopeTree::new();
        let child_id = tree.new_child(ScopeId::ROOT, ScopeKind::Function);
        assert_eq!(child_id, ScopeId(1));
        let child = tree.get(child_id);
        assert_eq!(child.parent, Some(ScopeId::ROOT));
        assert_eq!(child.kind, ScopeKind::Function);
    }

    #[test]
    fn test_scope_tree_new_child_inherits_shadow_counts() {
        let mut tree = ScopeTree::new();
        // Define a variable in root, incrementing shadow count
        tree.define(ScopeId::ROOT, "x".to_string(), SymbolId(1));
        tree.define(ScopeId::ROOT, "x".to_string(), SymbolId(2)); // shadow

        // Create child - should inherit shadow counts
        let child_id = tree.new_child(ScopeId::ROOT, ScopeKind::Block);
        let child = tree.get(child_id);
        assert_eq!(child.shadow_counts.get("x"), Some(&1));
    }

    #[test]
    fn test_scope_tree_define_no_shadowing() {
        let mut tree = ScopeTree::new();
        let output = tree.define(ScopeId::ROOT, "foo".to_string(), SymbolId(1));
        assert_eq!(output, "foo");
    }

    #[test]
    fn test_scope_tree_define_with_shadowing_same_scope() {
        let mut tree = ScopeTree::new();
        let out1 = tree.define(ScopeId::ROOT, "x".to_string(), SymbolId(1));
        let out2 = tree.define(ScopeId::ROOT, "x".to_string(), SymbolId(2));
        assert_eq!(out1, "x");
        assert_eq!(out2, "x$1");
    }

    #[test]
    fn test_scope_tree_define_multiple_shadows() {
        let mut tree = ScopeTree::new();
        let out1 = tree.define(ScopeId::ROOT, "x".to_string(), SymbolId(1));
        let out2 = tree.define(ScopeId::ROOT, "x".to_string(), SymbolId(2));
        let out3 = tree.define(ScopeId::ROOT, "x".to_string(), SymbolId(3));
        let out4 = tree.define(ScopeId::ROOT, "x".to_string(), SymbolId(4));
        assert_eq!(out1, "x");
        assert_eq!(out2, "x$1");
        assert_eq!(out3, "x$2");
        assert_eq!(out4, "x$3");
    }

    #[test]
    fn test_scope_tree_define_shadowing_from_parent() {
        let mut tree = ScopeTree::new();
        tree.define(ScopeId::ROOT, "x".to_string(), SymbolId(1));
        let child_id = tree.new_child(ScopeId::ROOT, ScopeKind::Block);
        // "x" in child shadows parent's "x"
        let output = tree.define(child_id, "x".to_string(), SymbolId(2));
        assert_eq!(output, "x$1");
    }

    #[test]
    fn test_scope_tree_define_continues_shadow_count_in_child() {
        let mut tree = ScopeTree::new();
        tree.define(ScopeId::ROOT, "x".to_string(), SymbolId(1));
        tree.define(ScopeId::ROOT, "x".to_string(), SymbolId(2)); // x$1 in parent
        let child_id = tree.new_child(ScopeId::ROOT, ScopeKind::Block);
        // Child inherits shadow_count of 1, so next shadow is x$2
        let output = tree.define(child_id, "x".to_string(), SymbolId(3));
        assert_eq!(output, "x$2");
    }

    #[test]
    fn test_scope_tree_resolve_in_current_scope() {
        let mut tree = ScopeTree::new();
        tree.define(ScopeId::ROOT, "foo".to_string(), SymbolId(42));
        let result = tree.resolve_in_scope(ScopeId::ROOT, "foo");
        assert_eq!(result, Some(SymbolId(42)));
    }

    #[test]
    fn test_scope_tree_resolve_in_parent_scope() {
        let mut tree = ScopeTree::new();
        tree.define(ScopeId::ROOT, "parent_var".to_string(), SymbolId(10));
        let child_id = tree.new_child(ScopeId::ROOT, ScopeKind::Function);
        let result = tree.resolve_in_scope(child_id, "parent_var");
        assert_eq!(result, Some(SymbolId(10)));
    }

    #[test]
    fn test_scope_tree_resolve_not_found() {
        let tree = ScopeTree::new();
        let result = tree.resolve_in_scope(ScopeId::ROOT, "nonexistent");
        assert!(result.is_none());
    }

    #[test]
    fn test_scope_tree_resolve_shadowed_in_child() {
        let mut tree = ScopeTree::new();
        tree.define(ScopeId::ROOT, "x".to_string(), SymbolId(1));
        let child_id = tree.new_child(ScopeId::ROOT, ScopeKind::Block);
        tree.define(child_id, "x".to_string(), SymbolId(2));
        // Resolve in child should find child's x
        let result = tree.resolve_in_scope(child_id, "x");
        assert_eq!(result, Some(SymbolId(2)));
        // Resolve in parent should find parent's x
        let result_parent = tree.resolve_in_scope(ScopeId::ROOT, "x");
        assert_eq!(result_parent, Some(SymbolId(1)));
    }

    #[test]
    fn test_scope_tree_resolve_with_generic_context() {
        let mut tree = ScopeTree::new();
        tree.define(ScopeId::ROOT, "foo".to_string(), SymbolId(1));

        let mut generic_map = HashMap::new();
        generic_map.insert("T".to_string(), SymbolId(100));
        let generic_context = vec![&generic_map];

        // Regular variable found first
        let result = tree.resolve(ScopeId::ROOT, "foo", &generic_context);
        assert_eq!(result, Some(SymbolId(1)));

        // Generic found in context
        let result_t = tree.resolve(ScopeId::ROOT, "T", &generic_context);
        assert_eq!(result_t, Some(SymbolId(100)));

        // Not found at all
        let result_none = tree.resolve(ScopeId::ROOT, "missing", &generic_context);
        assert!(result_none.is_none());
    }

    #[test]
    fn test_scope_tree_resolve_generic_context_priority() {
        let mut tree = ScopeTree::new();
        // Define "T" as a regular symbol
        tree.define(ScopeId::ROOT, "T".to_string(), SymbolId(1));

        let mut generic_map = HashMap::new();
        generic_map.insert("T".to_string(), SymbolId(100));
        let generic_context = vec![&generic_map];

        // Scope chain takes priority over generic context
        let result = tree.resolve(ScopeId::ROOT, "T", &generic_context);
        assert_eq!(result, Some(SymbolId(1)));
    }

    #[test]
    fn test_scope_tree_resolve_nested_generic_context() {
        let tree = ScopeTree::new();

        let mut outer_generics = HashMap::new();
        outer_generics.insert("T".to_string(), SymbolId(10));

        let mut inner_generics = HashMap::new();
        inner_generics.insert("U".to_string(), SymbolId(20));

        // Inner context should be checked first (last in vec = most recent)
        let context = vec![&outer_generics, &inner_generics];

        let result_u = tree.resolve(ScopeId::ROOT, "U", &context);
        assert_eq!(result_u, Some(SymbolId(20)));

        let result_t = tree.resolve(ScopeId::ROOT, "T", &context);
        assert_eq!(result_t, Some(SymbolId(10)));
    }

    #[test]
    fn test_scope_tree_parent() {
        let mut tree = ScopeTree::new();
        let child_id = tree.new_child(ScopeId::ROOT, ScopeKind::Function);
        let grandchild_id = tree.new_child(child_id, ScopeKind::Block);

        assert!(tree.parent(ScopeId::ROOT).is_none());
        assert_eq!(tree.parent(child_id), Some(ScopeId::ROOT));
        assert_eq!(tree.parent(grandchild_id), Some(child_id));
    }

    #[test]
    fn test_scope_tree_get_mut() {
        let mut tree = ScopeTree::new();
        tree.get_mut(ScopeId::ROOT)
            .symbols
            .insert("direct".to_string(), SymbolId(99));
        assert_eq!(
            tree.get(ScopeId::ROOT).symbols.get("direct"),
            Some(&SymbolId(99))
        );
    }

    #[test]
    fn test_scope_tree_deeply_nested_scopes() {
        let mut tree = ScopeTree::new();
        let mut current = ScopeId::ROOT;
        for i in 0..10 {
            current = tree.new_child(current, ScopeKind::Block);
            tree.define(current, format!("var_{}", i), SymbolId(i));
        }

        // Should be able to resolve all parent variables from deepest scope
        for i in 0..10 {
            let result = tree.resolve_in_scope(current, &format!("var_{}", i));
            assert_eq!(result, Some(SymbolId(i)));
        }
    }

    // ------------------------------------------------------------------------
    // FnContext Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_fn_context_new_basic() {
        let ctx = FnContext::new(ResolvedType::Unit, false, false);
        assert_eq!(ctx.return_type, ResolvedType::Unit);
        assert!(!ctx.is_async);
        assert!(!ctx.is_unsafe);
        assert!(ctx.generics.is_empty());
        assert!(ctx.self_type_name.is_none());
    }

    #[test]
    fn test_fn_context_new_async() {
        let ctx = FnContext::new(ResolvedType::Primitive(PrimitiveType::String), true, false);
        assert!(ctx.is_async);
        assert!(!ctx.is_unsafe);
    }

    #[test]
    fn test_fn_context_new_unsafe() {
        let ctx = FnContext::new(ResolvedType::Primitive(PrimitiveType::Number), false, true);
        assert!(!ctx.is_async);
        assert!(ctx.is_unsafe);
    }

    #[test]
    fn test_fn_context_generics() {
        let mut ctx = FnContext::new(ResolvedType::Unit, false, false);
        ctx.generics.insert("T".to_string(), SymbolId(1));
        ctx.generics.insert("U".to_string(), SymbolId(2));
        assert_eq!(ctx.generics.len(), 2);
        assert_eq!(ctx.generics.get("T"), Some(&SymbolId(1)));
    }

    #[test]
    fn test_fn_context_self_type() {
        let mut ctx = FnContext::new(ResolvedType::Unit, false, false);
        ctx.self_type_name = Some("Calculator".to_string());
        assert_eq!(ctx.self_type_name, Some("Calculator".to_string()));
    }

    // ------------------------------------------------------------------------
    // LoopContext Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_loop_context_new_basic() {
        let ctx = LoopContext::new(None, None);
        assert!(ctx.break_type.is_none());
        assert!(ctx.label.is_none());
    }

    #[test]
    fn test_loop_context_with_break_type() {
        let ctx = LoopContext::new(Some(ResolvedType::Primitive(PrimitiveType::Number)), None);
        assert!(ctx.break_type.is_some());
        assert_eq!(
            ctx.break_type,
            Some(ResolvedType::Primitive(PrimitiveType::Number))
        );
    }

    #[test]
    fn test_loop_context_with_label() {
        let ctx = LoopContext::new(None, Some("outer".to_string()));
        assert!(ctx.break_type.is_none());
        assert_eq!(ctx.label, Some("outer".to_string()));
    }

    #[test]
    fn test_loop_context_with_both() {
        let ctx = LoopContext::new(
            Some(ResolvedType::Primitive(PrimitiveType::Bool)),
            Some("my_loop".to_string()),
        );
        assert_eq!(
            ctx.break_type,
            Some(ResolvedType::Primitive(PrimitiveType::Bool))
        );
        assert_eq!(ctx.label, Some("my_loop".to_string()));
    }

    // ------------------------------------------------------------------------
    // ModuleContext Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_module_context_with_path_crate_root() {
        let ctx = ModuleContext::with_path(ModuleId(0), vec!["crate".to_string()]);
        assert_eq!(ctx.id, ModuleId(0));
        assert_eq!(ctx.name, "crate");
        assert_eq!(ctx.path, vec!["crate".to_string()]);
        assert!(ctx.items.is_empty());
        assert!(ctx.imports.is_empty());
    }

    #[test]
    fn test_module_context_with_path_nested() {
        let path = vec![
            "crate".to_string(),
            "utils".to_string(),
            "helpers".to_string(),
        ];
        let ctx = ModuleContext::with_path(ModuleId(5), path.clone());
        assert_eq!(ctx.id, ModuleId(5));
        assert_eq!(ctx.name, "helpers");
        assert_eq!(ctx.path, path);
    }

    #[test]
    fn test_module_context_with_path_empty() {
        let ctx = ModuleContext::with_path(ModuleId(0), vec![]);
        assert_eq!(ctx.name, "crate");
    }

    #[test]
    fn test_module_context_scope_tree_initialized() {
        let ctx = ModuleContext::with_path(ModuleId(0), vec!["crate".to_string()]);
        // Should have a root scope
        let root = ctx.scope_tree.get(ScopeId::ROOT);
        assert!(root.parent.is_none());
        assert_eq!(root.kind, ScopeKind::Module);
    }

    // ------------------------------------------------------------------------
    // ResolvedImport Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_resolved_import_simple() {
        let import = ResolvedImport {
            local_name: "HashMap".to_string(),
            path: vec![
                "std".to_string(),
                "collections".to_string(),
                "HashMap".to_string(),
            ],
            symbol_id: Some(SymbolId(42)),
            is_glob: false,
        };
        assert_eq!(import.local_name, "HashMap");
        assert!(!import.is_glob);
        assert_eq!(import.symbol_id, Some(SymbolId(42)));
    }

    #[test]
    fn test_resolved_import_glob() {
        let import = ResolvedImport {
            local_name: "*".to_string(),
            path: vec!["std".to_string(), "prelude".to_string()],
            symbol_id: None,
            is_glob: true,
        };
        assert!(import.is_glob);
        assert!(import.symbol_id.is_none());
    }

    #[test]
    fn test_resolved_import_aliased() {
        let import = ResolvedImport {
            local_name: "Map".to_string(),
            path: vec![
                "std".to_string(),
                "collections".to_string(),
                "HashMap".to_string(),
            ],
            symbol_id: Some(SymbolId(10)),
            is_glob: false,
        };
        assert_eq!(import.local_name, "Map");
        // Path still shows original
        assert_eq!(import.path.last(), Some(&"HashMap".to_string()));
    }

    // ------------------------------------------------------------------------
    // ProjectContext Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_project_context_new() {
        let ctx = ProjectContext::new();
        assert!(ctx.modules.is_empty());
        assert!(ctx.global_symbols.is_empty());
        assert!(ctx.module_order.is_empty());
        assert!(ctx.db.is_none());
    }

    #[test]
    fn test_project_context_default() {
        let ctx = ProjectContext::default();
        assert!(ctx.modules.is_empty());
    }

    #[test]
    fn test_project_context_add_module() {
        let mut ctx = ProjectContext::new();
        let path = vec!["crate".to_string(), "utils".to_string()];
        let module = ctx.add_module(ModuleId(0), path.clone());
        assert_eq!(module.path, path);
        assert_eq!(ctx.module_order.len(), 1);
        assert_eq!(ctx.module_order[0], "crate::utils");
    }

    #[test]
    fn test_project_context_add_module_duplicate_path() {
        let mut ctx = ProjectContext::new();
        let path = vec!["crate".to_string()];
        ctx.add_module(ModuleId(0), path.clone());
        ctx.add_module(ModuleId(1), path.clone()); // Same path
        // Should not duplicate in module_order
        assert_eq!(ctx.modules.len(), 1);
    }

    #[test]
    fn test_project_context_get_module() {
        let mut ctx = ProjectContext::new();
        ctx.add_module(ModuleId(0), vec!["crate".to_string(), "foo".to_string()]);

        let found = ctx.get_module("crate::foo");
        assert!(found.is_some());
        assert_eq!(found.unwrap().name, "foo");

        let not_found = ctx.get_module("crate::bar");
        assert!(not_found.is_none());
    }

    #[test]
    fn test_project_context_get_module_mut() {
        let mut ctx = ProjectContext::new();
        ctx.add_module(ModuleId(0), vec!["crate".to_string()]);

        let module = ctx.get_module_mut("crate").unwrap();
        // Just verify we can mutate by adding to imports
        module.imports.push(ResolvedImport {
            local_name: "Test".to_string(),
            path: vec!["test".to_string()],
            symbol_id: None,
            is_glob: false,
        });
        assert_eq!(ctx.get_module("crate").unwrap().imports.len(), 1);
    }

    #[test]
    fn test_project_context_register_and_resolve_global() {
        let mut ctx = ProjectContext::new();
        ctx.register_global("my_crate".to_string(), SymbolId(100));

        let result = ctx.resolve_global("my_crate");
        assert_eq!(result, Some(SymbolId(100)));

        let none = ctx.resolve_global("other_crate");
        assert!(none.is_none());
    }

    #[test]
    fn test_project_context_modules_in_order() {
        let mut ctx = ProjectContext::new();
        ctx.add_module(ModuleId(0), vec!["crate".to_string()]);
        ctx.add_module(ModuleId(1), vec!["crate".to_string(), "aaa".to_string()]);
        ctx.add_module(ModuleId(2), vec!["crate".to_string(), "bbb".to_string()]);

        let order: Vec<_> = ctx.modules_in_order().map(|(p, _)| p).collect();
        assert_eq!(order, vec!["crate", "crate::aaa", "crate::bbb"]);
    }

    #[test]
    fn test_project_context_resolve_path_global() {
        let mut ctx = ProjectContext::new();
        ctx.register_global("std".to_string(), SymbolId(1));

        let result = ctx.resolve_path(&["std".to_string()]);
        assert_eq!(result, Some(SymbolId(1)));
    }

    #[test]
    fn test_project_context_resolve_path_in_module() {
        let mut ctx = ProjectContext::new();
        let module = ctx.add_module(ModuleId(0), vec!["crate".to_string(), "utils".to_string()]);
        module
            .scope_tree
            .define(ScopeId::ROOT, "Helper".to_string(), SymbolId(42));

        let result = ctx.resolve_path(&[
            "crate".to_string(),
            "utils".to_string(),
            "Helper".to_string(),
        ]);
        assert_eq!(result, Some(SymbolId(42)));
    }

    #[test]
    fn test_project_context_resolve_path_empty() {
        let ctx = ProjectContext::new();
        let result = ctx.resolve_path(&[]);
        assert!(result.is_none());
    }

    #[test]
    fn test_project_context_resolve_path_module_only() {
        let mut ctx = ProjectContext::new();
        ctx.add_module(ModuleId(0), vec!["crate".to_string()]);
        // Path is exactly the module - returns None (modules aren't symbols)
        let result = ctx.resolve_path(&["crate".to_string()]);
        assert!(result.is_none());
    }

    #[test]
    fn test_project_context_external_impls() {
        let mut ctx = ProjectContext::new();
        let impl_info = ImplInfo {
            trait_name: "std::fmt::Display".to_string(),
            generic_bindings: HashMap::new(),
            associated_types: HashMap::new(),
        };
        ctx.external_impls.insert(
            (
                "std::string::String".to_string(),
                "std::fmt::Display".to_string(),
            ),
            impl_info,
        );

        assert!(ctx.external_type_implements_trait("std::string::String", "std::fmt::Display"));
        assert!(!ctx.external_type_implements_trait("std::string::String", "std::io::Read"));
    }

    #[test]
    fn test_project_context_get_external_impl() {
        let mut ctx = ProjectContext::new();
        let mut associated_types = HashMap::new();
        associated_types.insert("Output".to_string(), ResolvedType::Unit);
        let impl_info = ImplInfo {
            trait_name: "MyTrait".to_string(),
            generic_bindings: HashMap::new(),
            associated_types,
        };
        ctx.external_impls
            .insert(("MyType".to_string(), "MyTrait".to_string()), impl_info);

        let found = ctx.get_external_impl("MyType", "MyTrait");
        assert!(found.is_some());
        assert!(found.unwrap().associated_types.contains_key("Output"));

        let not_found = ctx.get_external_impl("OtherType", "MyTrait");
        assert!(not_found.is_none());
    }

    #[test]
    fn test_project_context_get_external_impls_for_type() {
        let mut ctx = ProjectContext::new();
        ctx.external_impls.insert(
            ("Vec".to_string(), "Clone".to_string()),
            ImplInfo {
                trait_name: "Clone".to_string(),
                generic_bindings: HashMap::new(),
                associated_types: HashMap::new(),
            },
        );
        ctx.external_impls.insert(
            ("Vec".to_string(), "Debug".to_string()),
            ImplInfo {
                trait_name: "Debug".to_string(),
                generic_bindings: HashMap::new(),
                associated_types: HashMap::new(),
            },
        );
        ctx.external_impls.insert(
            ("String".to_string(), "Clone".to_string()),
            ImplInfo {
                trait_name: "Clone".to_string(),
                generic_bindings: HashMap::new(),
                associated_types: HashMap::new(),
            },
        );

        let vec_impls = ctx.get_external_impls_for_type("Vec");
        assert_eq!(vec_impls.len(), 2);

        let string_impls = ctx.get_external_impls_for_type("String");
        assert_eq!(string_impls.len(), 1);
    }

    #[test]
    fn test_project_context_debug_impl() {
        let ctx = ProjectContext::new();
        // Should not panic
        let debug_str = format!("{:?}", ctx);
        assert!(debug_str.contains("ProjectContext"));
    }

    // ------------------------------------------------------------------------
    // ParsedModule Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_parsed_module_new() {
        use std::path::PathBuf;
        let file_path = PathBuf::from("/src/lib.rs");
        let ast = syn::parse_str::<syn::File>("fn main() {}").unwrap();
        let path = vec!["crate".to_string()];

        let module = ParsedModule::new(file_path.clone(), ast, path.clone());
        assert_eq!(module.file_path, file_path);
        assert_eq!(module.path, path);
    }
}
