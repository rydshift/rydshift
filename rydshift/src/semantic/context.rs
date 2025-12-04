//! Context management for semantic analysis.
//!
//! This module provides arena-based scope management and context frames
//! for tracking function/loop state during analysis.

use std::collections::HashMap;

use super::{ModuleId, ResolvedItem, ResolvedType, SymbolId, SymbolTable};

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
pub struct FnContext<'id> {
    /// The expected return type of this function.
    pub return_type: ResolvedType<'id>,
    /// Whether this function is async.
    pub is_async: bool,
    /// Whether this function is in an unsafe block/fn.
    pub is_unsafe: bool,
    /// Generic type parameters in scope (name -> SymbolId).
    pub generics: HashMap<String, SymbolId>,
    /// The Self type when inside an impl block (e.g., "Calculator").
    pub self_type_name: Option<String>,
}

impl<'id> FnContext<'id> {
    /// Create a new function context.
    pub fn new(return_type: ResolvedType<'id>, is_async: bool, is_unsafe: bool) -> Self {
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
pub struct LoopContext<'id> {
    /// The expected type of `break` expressions (None if no typed break yet).
    pub break_type: Option<ResolvedType<'id>>,
    /// The loop label (e.g., 'outer in `'outer: loop { ... }`).
    pub label: Option<String>,
}

impl<'id> LoopContext<'id> {
    /// Create a new loop context.
    pub fn new(break_type: Option<ResolvedType<'id>>, label: Option<String>) -> Self {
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
///
/// Note: ModuleContext doesn't implement Default because it requires a ModuleId
/// which needs a generativity guard. Use ModuleContext::new(id) instead.
#[derive(Debug)]
pub struct ModuleContext<'id> {
    /// Unique identifier for this module (for lifetime branding).
    pub id: ModuleId<'id>,
    /// The scope tree for this module.
    pub scope_tree: ScopeTree,
    /// All symbols defined in this module.
    pub symbol_table: SymbolTable<'id>,
    /// Resolved top-level items (functions, structs, enums, etc.).
    pub items: Vec<ResolvedItem<'id>>,
    /// Resolved imports (use statements).
    pub imports: Vec<ResolvedImport>,
    /// The module's path from the crate root (e.g., ["crate", "utils", "helpers"]).
    pub path: Vec<String>,
    /// The module's simple name (last segment of path).
    pub name: String,
    /// Parent module path (None for crate root).
    pub parent_path: Option<Vec<String>>,
}

impl<'id> ModuleContext<'id> {
    /// Create a new module context with the given module ID.
    pub fn new(id: ModuleId<'id>) -> Self {
        Self {
            id,
            scope_tree: ScopeTree::new(),
            symbol_table: SymbolTable::new(),
            items: Vec::new(),
            imports: Vec::new(),
            path: vec!["crate".to_string()],
            name: "crate".to_string(),
            parent_path: None,
        }
    }

    /// Create a new module context with a specific path.
    pub fn with_path(id: ModuleId<'id>, path: Vec<String>) -> Self {
        let name = path.last().cloned().unwrap_or_else(|| "crate".to_string());
        let parent_path = if path.len() > 1 {
            Some(path[..path.len() - 1].to_vec())
        } else {
            None
        };
        Self {
            id,
            scope_tree: ScopeTree::new(),
            symbol_table: SymbolTable::new(),
            items: Vec::new(),
            imports: Vec::new(),
            path,
            name,
            parent_path,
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
/// type registry for external type resolution (std, core, external crates).
#[derive(Debug)]
pub struct ProjectContext<'id> {
    /// All modules in the project, keyed by their path (e.g., "crate::utils::helpers").
    pub modules: HashMap<String, ModuleContext<'id>>,
    /// Global symbols visible across all modules (crate roots, externs).
    pub global_symbols: HashMap<String, SymbolId>,
    /// Module discovery order (for deterministic iteration).
    pub module_order: Vec<String>,
    /// Type registry for external type resolution (from rustdoc JSON).
    pub registry: Option<crate::registry::TypeRegistry>,
}

impl<'id> ProjectContext<'id> {
    /// Create a new project context.
    pub fn new() -> Self {
        Self {
            modules: HashMap::new(),
            global_symbols: HashMap::new(),
            module_order: Vec::new(),
            registry: None,
        }
    }

    /// Add a module to the project.
    pub fn add_module(&mut self, id: ModuleId<'id>, path: Vec<String>) -> &mut ModuleContext<'id> {
        let path_str = path.join("::");
        self.module_order.push(path_str.clone());
        self.modules
            .entry(path_str.clone())
            .or_insert_with(|| ModuleContext::with_path(id, path));
        self.modules.get_mut(&path_str).unwrap()
    }

    /// Get a module by its path.
    pub fn get_module(&self, path: &str) -> Option<&ModuleContext<'id>> {
        self.modules.get(path)
    }

    /// Get a mutable module by its path.
    pub fn get_module_mut(&mut self, path: &str) -> Option<&mut ModuleContext<'id>> {
        self.modules.get_mut(path)
    }

    /// Iterate over all modules in discovery order.
    pub fn modules_in_order(&self) -> impl Iterator<Item = (&str, &ModuleContext<'id>)> {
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
}

impl<'id> Default for ProjectContext<'id> {
    fn default() -> Self {
        Self::new()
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
    /// The module's simple name.
    pub name: String,
}

impl ParsedModule {
    /// Create a new parsed module.
    pub fn new(file_path: std::path::PathBuf, ast: syn::File, path: Vec<String>) -> Self {
        let name = path.last().cloned().unwrap_or_else(|| "crate".to_string());
        Self {
            file_path,
            ast,
            path,
            name,
        }
    }
}
