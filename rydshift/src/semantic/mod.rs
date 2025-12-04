//! # Semantic Analyzer Main Module (Exhaustive & Final)
//!
//! This module contains the core logic for the semantic analysis phase.
//! It defines the `SemanticAnalyzer` struct, which traverses the `syn` AST,
//! resolves symbols and types, and builds our high-level Intermediate Representation (IR).

#![allow(dead_code)]

// --- Module Structure ---
pub mod analyze;
pub mod blocks;
pub mod context;
pub mod patterns;
pub mod statements;
pub mod types;

pub use blocks::*;
pub use context::*;
pub use patterns::*;
pub use statements::*;
pub use types::*;


// --- Crates ---
use generativity::{Guard, Id};
use std::collections::HashMap;
use syn::visit::Visit;

// --- Core Data Structures ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ModuleId<'id>(pub Id<'id>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SymbolId(pub usize);

impl SymbolId {
    /// Creates a placeholder SymbolId for standard library types.
    /// These are not registered in the symbol table.
    pub const fn stdlib_placeholder() -> Self {
        Self(usize::MAX)
    }
}

/// The result of resolving a name or path.
///
/// This is the unified type for what any identifier or path resolves to,
/// enabling a single resolution entry point for the semantic analyzer.
#[derive(Debug, Clone)]
pub enum ResolvedName<'id> {
    /// A symbol in the current module's scope or symbol table.
    Symbol(SymbolId),
    /// A type from the TypeRegistry (std/core/external crates).
    Type(ResolvedType<'id>),
    /// A module namespace (for path resolution like `foo::bar`).
    Module(ModuleId<'id>),
}

#[derive(Debug)]
pub struct SymbolTable<'id> {
    symbols: HashMap<SymbolId, SymbolInfo<'id>>,
    next_id: usize,
}

impl<'id> SymbolTable<'id> {
    pub fn new() -> Self {
        Self {
            symbols: HashMap::new(),
            next_id: 0,
        }
    }
    pub fn add(&mut self, symbol_info: SymbolInfo<'id>) -> SymbolId {
        let id = SymbolId(self.next_id);
        self.next_id += 1;
        self.symbols.insert(id, symbol_info);
        id
    }
    pub fn get(&self, id: SymbolId) -> Option<&SymbolInfo<'id>> {
        self.symbols.get(&id)
    }
    pub fn get_mut(&mut self, id: SymbolId) -> Option<&mut SymbolInfo<'id>> {
        self.symbols.get_mut(&id)
    }
    /// Iterate over all symbols in the table
    pub fn iter(&self) -> impl Iterator<Item = (&SymbolId, &SymbolInfo<'id>)> {
        self.symbols.iter()
    }
}


/// A generic parameter definition with its name and trait bounds.
#[derive(Debug, Clone)]
pub struct GenericParamDef<'id> {
    pub name: String,
    pub bounds: Vec<ResolvedType<'id>>,
}

/// Type alias for backwards compatibility during migration.
/// New code should use `ModuleContext` directly.
pub type Module<'id> = ModuleContext<'id>;

/// Represents the detailed information stored for each symbol.
#[derive(Debug, Clone)]
pub enum SymbolInfo<'id> {
    Variable {
        name: String,
        ty: ResolvedType<'id>,
    },
    Function {
        name: String,
        signature: FunctionType<'id>,
        generics: Vec<GenericParamDef<'id>>,
        /// The name of the type this function belongs to (for impl methods)
        owner_type: Option<String>,
        /// Destructuring patterns for each parameter. If None, the parameter is a simple identifier.
        param_patterns: Vec<Option<ResolvedPattern<'id>>>,
    },
    Struct {
        name: String,
        fields: Vec<(String, ResolvedType<'id>)>,
        generics: Vec<GenericParamDef<'id>>,
        inherent_methods: HashMap<String, SymbolId>,
        implemented_traits: HashMap<SymbolId, ImplInfo<'id>>,
    },
    Enum {
        name: String,
        variants: HashMap<String, EnumVariant<'id>>,
        generics: Vec<GenericParamDef<'id>>,
        inherent_methods: HashMap<String, SymbolId>,
        implemented_traits: HashMap<SymbolId, ImplInfo<'id>>,
    },
    Trait {
        name: String,
        generics: Vec<GenericParamDef<'id>>,
        /// Associated types declared in the trait (e.g., `type Item;`)
        associated_types: Vec<String>,
        /// Method signatures (name -> signature)
        method_signatures: HashMap<String, FunctionType<'id>>,
    },
    TypeAlias {
        name: String,
        target: ResolvedType<'id>,
    },
    GenericParam {
        name: String,
        bounds: Vec<ResolvedType<'id>>,
    },
    /// Represents a `#[wasm_bindgen]` module. The code within is not translated
    /// but is compiled to WASM and imported by the generated TypeScript.
    WasmBindgenModule {
        functions: HashMap<String, SymbolId>,
    },
    /// Represents a generic `extern` block for FFI.
    ForeignModule {
        name: String,
        functions: HashMap<String, SymbolId>,
    },
    /// Represents an inline module declaration (`mod name { ... }`).
    Module {
        name: String,
        items: Vec<SymbolId>,
    },
    /// Represents a static variable (`static NAME: Type = value`).
    Static {
        name: String,
        ty: ResolvedType<'id>,
        is_mutable: bool,
    },
}

#[derive(Debug, Clone)]
pub struct ImplInfo<'id> {
    pub trait_name: String,
    pub generic_bindings: HashMap<String, ResolvedType<'id>>,
    pub associated_types: HashMap<String, ResolvedType<'id>>,
}

#[derive(Debug, Clone)]
pub enum EnumVariant<'id> {
    Unit,
    Tuple(Vec<ResolvedType<'id>>),
    Struct(Vec<(String, ResolvedType<'id>)>),
}

// --- The Analyzer ---

pub struct SemanticAnalyzer<'a, 'id> {
    /// The module being analyzed (contains scope_tree, symbol_table, items).
    pub(super) module: &'a mut ModuleContext<'id>,

    // --- Scope tracking (index into module's scope_tree) ---
    /// Current scope ID (index into module.scope_tree).
    pub(super) current_scope: ScopeId,

    // --- Context frames (replace parallel stacks) ---
    /// Stack of function contexts (return type, async, unsafe, generics, self type).
    pub(super) fn_stack: Vec<FnFrame<'id>>,
    /// Stack of loop contexts (break type, label).
    pub(super) loop_stack: Vec<LoopFrame<'id>>,

    // --- Generic context (still needed for cross-scope generic resolution) ---
    /// Stack of generic type parameter scopes.
    /// Each entry maps generic param names (T, U) to their SymbolIds.
    pub(super) generic_context_stack: Vec<HashMap<String, SymbolId>>,

    /// Optional type registry for external type resolution (from rustdoc JSON).
    pub(super) registry: Option<&'a crate::registry::TypeRegistry>,

    /// Optional project context for cross-module resolution.
    /// When set, enables resolving paths to other modules in the project.
    pub(super) project: Option<&'a ProjectContext<'a, 'id>>,
}

// --- Compatibility helpers for gradual migration ---
impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Get the current function's return type (if inside a function).
    pub(super) fn current_return_type(&self) -> Option<&ResolvedType<'id>> {
        self.fn_stack.last().map(|f| &f.return_type)
    }

    /// Check if we're in an async context.
    pub(super) fn is_async_context(&self) -> bool {
        self.fn_stack.last().map(|f| f.is_async).unwrap_or(false)
    }

    /// Check if we're in an unsafe context.
    pub(super) fn is_unsafe_context(&self) -> bool {
        self.fn_stack.last().map(|f| f.is_unsafe).unwrap_or(false)
    }

    /// Get the current Self type name (if inside an impl).
    pub(super) fn current_self_type_name(&self) -> Option<&str> {
        self.fn_stack
            .iter()
            .rev()
            .find_map(|f| f.self_type_name.as_deref())
    }

    /// Get the current loop's break type (if inside a loop).
    pub(super) fn current_loop_break_type(&self) -> Option<&Option<ResolvedType<'id>>> {
        self.loop_stack.last().map(|l| &l.break_type)
    }

    /// Get the current loop's label (if inside a loop).
    pub(super) fn current_loop_label(&self) -> Option<&str> {
        self.loop_stack.last().and_then(|l| l.label.as_deref())
    }

    /// Find the break type for a labeled loop.
    pub(super) fn find_loop_break_type(&self, label: Option<&str>) -> Option<&Option<ResolvedType<'id>>> {
        match label {
            Some(target_label) => {
                self.loop_stack
                    .iter()
                    .rev()
                    .find(|l| l.label.as_deref() == Some(target_label))
                    .map(|l| &l.break_type)
            }
            None => self.current_loop_break_type(),
        }
    }

    // --- Scope management helpers ---

    /// Enter a new child scope of the given kind.
    pub(super) fn enter_scope(&mut self, kind: ScopeKind) {
        let new_scope = self.module.scope_tree.new_child(self.current_scope, kind);
        self.current_scope = new_scope;
    }

    /// Leave the current scope, returning to the parent.
    pub(super) fn leave_scope(&mut self) {
        if let Some(parent) = self.module.scope_tree.parent(self.current_scope) {
            self.current_scope = parent;
        }
    }

    /// Define a symbol in the current scope.
    /// Returns the output name (may be renamed for shadowing, e.g., "x$1").
    pub(super) fn define_in_scope(&mut self, name: String, id: SymbolId) -> String {
        self.module.scope_tree.define(self.current_scope, name, id)
    }

    /// Resolve a name in the current scope (walks parent chain + generic context).
    pub(super) fn resolve_in_scope(&self, name: &str) -> Option<SymbolId> {
        self.module.scope_tree.resolve(self.current_scope, name, &self.generic_context_stack)
    }

    // --- Unified Name Resolution ---

    /// Resolve a single identifier using the layered resolution chain.
    ///
    /// Resolution order:
    /// 1. Generic context stack (for type parameters like T, U)
    /// 2. Current + parent scopes via scope_tree
    /// 3. Module-local symbols (via imports)
    /// 4. Other modules / crate root (project context)
    /// 5. Type registry (std/core)
    pub fn resolve_ident(&self, name: &str) -> Option<ResolvedName<'id>> {
        // 1-2. Check scope chain + generic context
        if let Some(sym) = self.resolve_in_scope(name) {
            return Some(ResolvedName::Symbol(sym));
        }

        // 3. Check imports - currently handled by scope (TypeAlias entries)
        // TODO: Add explicit import resolution when imports Vec is populated

        // 4. Other modules / crate root (via project context)
        if let Some(project) = self.project {
            // Try to resolve as a global symbol (crate name, extern crate)
            if let Some(sym) = project.resolve_global(name) {
                return Some(ResolvedName::Symbol(sym));
            }
            // For multi-segment paths starting with this name, resolve_path handles it
        }

        // 5. Type registry (std/core)
        if let Some(registry) = self.registry
            && let Some(item) = registry.get_by_name(name).into_iter().next()
        {
            // Convert registry item to ResolvedType
            let resolved_type = self.convert_registry_item_to_resolved_name(item);
            return Some(resolved_type);
        }

        None
    }

    /// Resolve a path (e.g., `foo::bar::Baz`) using the layered resolution chain.
    ///
    /// For single-segment paths, delegates to `resolve_ident`.
    /// For multi-segment paths, resolves the first segment and then walks
    /// through namespaces for subsequent segments.
    pub fn resolve_path(&self, segments: &[String]) -> Option<ResolvedName<'id>> {
        match segments {
            [] => None,
            [single] => self.resolve_ident(single),
            [first, rest @ ..] => {
                let base = self.resolve_ident(first)?;
                self.resolve_path_from_base(base, rest)
            }
        }
    }

    /// Continue resolving a path from an already-resolved base.
    fn resolve_path_from_base(
        &self,
        mut base: ResolvedName<'id>,
        rest: &[String],
    ) -> Option<ResolvedName<'id>> {
        for seg in rest {
            base = match base {
                ResolvedName::Module(m) => self.resolve_in_module_namespace(m, seg)?,
                ResolvedName::Symbol(sym) => self.resolve_in_symbol_namespace(sym, seg)?,
                ResolvedName::Type(ref ty) => self.resolve_in_type_namespace(ty, seg)?,
            };
        }
        Some(base)
    }

    /// Resolve a name within a module's namespace.
    ///
    /// Note: Currently `ModuleId` is just a lifetime brand and doesn't identify
    /// the module. For cross-module resolution, use `ProjectContext::resolve_path`
    /// with the full module path instead.
    fn resolve_in_module_namespace(&self, _module_id: ModuleId<'id>, _name: &str) -> Option<ResolvedName<'id>> {
        // ModuleId is a branding token, not a lookup key.
        // Cross-module resolution requires the module path string.
        // For now, this returns None. Use ProjectContext::resolve_path for cross-module lookups.
        None
    }

    /// Resolve a name within a symbol's namespace (e.g., associated items).
    fn resolve_in_symbol_namespace(&self, sym: SymbolId, name: &str) -> Option<ResolvedName<'id>> {
        // Handle associated items: MyType::method, MyTrait::Assoc
        if let Some(info) = self.module.symbol_table.get(sym) {
            match info {
                SymbolInfo::Struct { inherent_methods, .. } => {
                    if let Some(&method_id) = inherent_methods.get(name) {
                        return Some(ResolvedName::Symbol(method_id));
                    }
                }
                SymbolInfo::Enum { inherent_methods, variants, .. } => {
                    // Check variants first
                    if variants.contains_key(name) {
                        return Some(ResolvedName::Symbol(sym)); // Return enum itself for variant access
                    }
                    if let Some(&method_id) = inherent_methods.get(name) {
                        return Some(ResolvedName::Symbol(method_id));
                    }
                }
                SymbolInfo::Trait { associated_types, method_signatures, .. } => {
                    if associated_types.contains(&name.to_string()) {
                        // Associated type - return as a symbol reference
                        return Some(ResolvedName::Symbol(sym));
                    }
                    if method_signatures.contains_key(name) {
                        return Some(ResolvedName::Symbol(sym));
                    }
                }
                SymbolInfo::Module { items, .. } => {
                    // Inline module - search its items
                    for &item_id in items {
                        if let Some(item_info) = self.module.symbol_table.get(item_id) {
                            let item_name = match item_info {
                                SymbolInfo::Function { name, .. } => Some(name.as_str()),
                                SymbolInfo::Struct { name, .. } => Some(name.as_str()),
                                SymbolInfo::Enum { name, .. } => Some(name.as_str()),
                                SymbolInfo::Trait { name, .. } => Some(name.as_str()),
                                SymbolInfo::TypeAlias { name, .. } => Some(name.as_str()),
                                _ => None,
                            };
                            if item_name == Some(name) {
                                return Some(ResolvedName::Symbol(item_id));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// Resolve a name within a type's namespace (for registry types).
    fn resolve_in_type_namespace(&self, ty: &ResolvedType<'id>, name: &str) -> Option<ResolvedName<'id>> {
        // For types from the registry, look up associated items
        if let Some(registry) = self.registry {
            let type_name = match ty {
                ResolvedType::Named(named) => &named.name,
                ResolvedType::Generic(generic) => &generic.base.name,
                _ => return None,
            };

            // Try to find a method on this type
            if let Some(_method) = registry.find_method(type_name, name) {
                // Return as a type since we can't create a proper SymbolId for registry items
                return Some(ResolvedName::Type(ty.clone()));
            }
        }
        None
    }

    /// Convert a registry item to a ResolvedName.
    fn convert_registry_item_to_resolved_name(&self, item: &crate::registry::RegistryItem) -> ResolvedName<'id> {
        use crate::registry::RegistryItem;

        let named_type = match item {
            RegistryItem::Struct(s) => NamedType {
                name: s.name.clone(),
                id: SymbolId::stdlib_placeholder(),
                token: self.module.id,
            },
            RegistryItem::Enum(e) => NamedType {
                name: e.name.clone(),
                id: SymbolId::stdlib_placeholder(),
                token: self.module.id,
            },
            RegistryItem::Trait(t) => NamedType {
                name: t.name.clone(),
                id: SymbolId::stdlib_placeholder(),
                token: self.module.id,
            },
            _ => {
                return ResolvedName::Type(ResolvedType::Unknown);
            }
        };

        ResolvedName::Type(ResolvedType::Named(named_type))
    }

    // --- Function context helpers ---

    /// Enter a function context.
    pub(super) fn enter_function(&mut self, return_type: ResolvedType<'id>, is_async: bool, is_unsafe: bool) {
        self.fn_stack.push(FnFrame::new(return_type, is_async, is_unsafe));
    }

    /// Enter a function context with self type (for impl methods).
    pub(super) fn enter_method(&mut self, return_type: ResolvedType<'id>, is_async: bool, is_unsafe: bool, self_type_name: String) {
        let mut frame = FnFrame::new(return_type, is_async, is_unsafe);
        frame.self_type_name = Some(self_type_name);
        self.fn_stack.push(frame);
    }

    /// Leave the current function context.
    pub(super) fn leave_function(&mut self) {
        self.fn_stack.pop();
    }

    // --- Loop context helpers ---

    /// Enter a loop context.
    pub(super) fn enter_loop(&mut self, break_type: Option<ResolvedType<'id>>, label: Option<String>) {
        self.loop_stack.push(LoopFrame::new(break_type, label));
    }

    /// Leave the current loop context.
    pub(super) fn leave_loop(&mut self) {
        self.loop_stack.pop();
    }
}

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    // This is the new, central dispatcher for analyzing items.
    // It will call dedicated helpers from the `src/semantic/analyze/items/` directory.
    fn analyze_item(&mut self, item: &syn::Item) -> ResolvedItem<'id> {
        match item {
            syn::Item::Fn(i) => self.analyze_item_fn(i),
            syn::Item::Struct(i) => self.analyze_item_struct(i),
            syn::Item::Enum(i) => self.analyze_item_enum(i),
            syn::Item::Impl(i) => self.analyze_item_impl(i),
            syn::Item::Trait(i) => self.analyze_item_trait(i),
            syn::Item::Type(i) => self.analyze_item_type_alias(i),
            syn::Item::Const(i) => self.analyze_item_const(i),
            syn::Item::Use(i) => self.analyze_item_use(i),
            syn::Item::ForeignMod(i) => self.analyze_item_foreign_mod(i),
            syn::Item::Mod(i) => self.analyze_item_mod(i),
            syn::Item::Static(i) => self.analyze_item_static(i),
            _ => ResolvedItem::ForeignModule, // Placeholder for less common items
        }
    }

    // --- Context Management & Resolution ---

    /// Pushes a new generic context onto the stack when entering a generic scope.
    fn enter_generic_scope(&mut self, generics: &syn::Generics) {
        let mut generic_scope = HashMap::new();
        // 1. Register names
        for param in &generics.params {
            if let syn::GenericParam::Type(type_param) = param {
                let name = type_param.ident.to_string();
                let info = SymbolInfo::GenericParam {
                    name: name.clone(),
                    bounds: Vec::new(),
                };
                let id = self.module.symbol_table.add(info);
                generic_scope.insert(name, id);
            }
        }
        self.generic_context_stack.push(generic_scope);

        // 2. Collect bounds to resolve (to avoid borrow checker issues)
        let mut updates: Vec<(SymbolId, Vec<ResolvedType<'id>>)> = Vec::new();

        // From inline bounds: <T: Add>
        for param in &generics.params {
            if let syn::GenericParam::Type(type_param) = param
                && !type_param.bounds.is_empty()
                && let Some(id) = self
                    .generic_context_stack
                    .last()
                    .unwrap()
                    .get(&type_param.ident.to_string())
                    .copied()
            {
                let mut resolved_bounds = Vec::new();

                for bound in &type_param.bounds {
                    if let syn::TypeParamBound::Trait(trait_bound) = bound {
                        let ty = syn::Type::Path(syn::TypePath {
                            qself: None,
                            path: trait_bound.path.clone(),
                        });
                        resolved_bounds.push(self.resolve_type(&ty));
                    }
                }

                if !resolved_bounds.is_empty() {
                    updates.push((id, resolved_bounds));
                }
            }
        }

        // From where clause: where T: Add
        if let Some(where_clause) = &generics.where_clause {
            for predicate in &where_clause.predicates {
                if let syn::WherePredicate::Type(predicate_type) = predicate {
                    // Resolve the bounded type (T)
                    let bounded_ty = self.resolve_type(&predicate_type.bounded_ty);

                    if let ResolvedType::Named(named_ty) = bounded_ty {
                        let mut resolved_bounds = Vec::new();
                        for bound in &predicate_type.bounds {
                            if let syn::TypeParamBound::Trait(trait_bound) = bound {
                                let ty = syn::Type::Path(syn::TypePath {
                                    qself: None,
                                    path: trait_bound.path.clone(),
                                });
                                resolved_bounds.push(self.resolve_type(&ty));
                            }
                        }
                        if !resolved_bounds.is_empty() {
                            updates.push((named_ty.id, resolved_bounds));
                        }
                    }
                }
            }
        }

        // 3. Apply updates
        for (id, new_bounds) in updates {
            if let Some(SymbolInfo::GenericParam { bounds, .. }) =
                self.module.symbol_table.get_mut(id)
            {
                bounds.extend(new_bounds);
            }
        }
    }

    /// Pops the generic context from the stack when leaving a generic scope.
    fn leave_generic_scope(&mut self) {
        self.generic_context_stack.pop();
    }

    /// Collects generic parameters with their bounds from the current generic scope.
    /// Must be called after `enter_generic_scope`.
    pub(crate) fn collect_generic_params(
        &self,
        generics: &syn::Generics,
    ) -> Vec<GenericParamDef<'id>> {
        let current_scope = match self.generic_context_stack.last() {
            Some(scope) => scope,
            None => return Vec::new(),
        };

        generics
            .params
            .iter()
            .filter_map(|param| {
                if let syn::GenericParam::Type(type_param) = param {
                    let name = type_param.ident.to_string();
                    // Look up the symbol to get the resolved bounds
                    let bounds = if let Some(id) = current_scope.get(&name) {
                        if let Some(SymbolInfo::GenericParam { bounds, .. }) =
                            self.module.symbol_table.get(*id)
                        {
                            bounds.clone()
                        } else {
                            Vec::new()
                        }
                    } else {
                        Vec::new()
                    };
                    Some(GenericParamDef { name, bounds })
                } else {
                    None
                }
            })
            .collect()
    }
}

// The main `Visit` implementation for the analyzer.
impl<'ast, 'id> Visit<'ast> for SemanticAnalyzer<'_, 'id> {
    fn visit_file(&mut self, file: &'ast syn::File) {
        // First pass: Define all top-level types (structs, enums, traits) and functions
        // so they are known before we analyze function bodies and impls.
        for item in &file.items {
            match item {
                syn::Item::Struct(i) => {
                    self.pre_declare_struct(i);
                }
                syn::Item::Enum(i) => {
                    self.pre_declare_enum(i);
                }
                syn::Item::Trait(i) => {
                    self.pre_declare_trait(i);
                }
                syn::Item::Fn(i) => {
                    self.pre_declare_fn(i);
                }
                _ => {}
            }
        }

        // Second pass: Analyze all items in detail.
        for item in &file.items {
            let analyzed = self.analyze_item(item);
            self.module.items.push(analyzed);
        }
    }
}

/// The main entry point for the semantic analysis phase.
pub fn analyze_file<'id>(file: &syn::File, guard: Guard<'id>) -> Result<ModuleContext<'id>, ()> {
    analyze_file_with_registry(file, guard, None)
}

/// Entry point for semantic analysis with an optional type registry.
///
/// The registry provides type information for external dependencies (including std/core)
/// parsed from rustdoc JSON output.
pub fn analyze_file_with_registry<'id>(
    file: &syn::File,
    guard: Guard<'id>,
    registry: Option<&crate::registry::TypeRegistry>,
) -> Result<ModuleContext<'id>, ()> {
    let module_id = ModuleId(guard.into());
    let mut module = ModuleContext::new(module_id);
    let mut analyzer = SemanticAnalyzer {
        module: &mut module,
        current_scope: ScopeId::ROOT,
        fn_stack: Vec::new(),
        loop_stack: Vec::new(),
        generic_context_stack: Vec::new(),
        registry,
        project: None,
    };
    analyzer.visit_file(file);
    Ok(module)
}

// ============================================================================
// Project Analysis (Multi-file)
// ============================================================================

/// Error type for project analysis.
#[derive(Debug)]
pub enum ProjectError {
    /// Failed to parse a file.
    ParseError(String),
    /// Failed to analyze a module.
    AnalysisError(String),
}

impl std::fmt::Display for ProjectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            ProjectError::AnalysisError(msg) => write!(f, "Analysis error: {}", msg),
        }
    }
}

impl std::error::Error for ProjectError {}

/// Result of analyzing an entire project.
///
/// Contains all analyzed modules and the project context with cross-module information.
pub struct AnalyzedProject<'a, 'id> {
    /// The project context with module map and global symbols.
    /// All analyzed modules are stored in context.modules.
    pub context: ProjectContext<'a, 'id>,
}

/// Analyze an entire project (multiple modules).
///
/// This function performs a two-pass analysis:
/// 1. **Pass 1 (Collection)**: Parse all files and collect top-level definitions
///    (structs, enums, functions, etc.) so they're known before analyzing bodies.
/// 2. **Pass 2 (Analysis)**: Full semantic analysis of each module with cross-module
///    resolution enabled.
///
/// # Arguments
/// * `parsed_modules` - Pre-parsed modules (use `ParsedModule::new()` to create)
/// * `guard` - Generativity guard for the lifetime marker
/// * `registry` - Optional type registry for external types (std/core)
///
/// # Example
/// ```ignore
/// use rydshift::semantic::{analyze_project, ParsedModule};
///
/// let modules = vec![
///     ParsedModule::new(
///         PathBuf::from("src/lib.rs"),
///         syn::parse_file(&source)?,
///         vec!["crate".to_string()],
///     ),
/// ];
///
/// generativity::make_guard!(guard);
/// let project = analyze_project(&modules, guard, None)?;
/// ```
pub fn analyze_project<'a, 'id>(
    parsed_modules: &[ParsedModule],
    guard: Guard<'id>,
    registry: Option<&'a crate::registry::TypeRegistry>,
) -> Result<AnalyzedProject<'a, 'id>, ProjectError> {
    let mut project_context = ProjectContext::new(registry);
    let module_id = ModuleId(guard.into());

    // Pass 1: Create module entries and collect top-level definitions
    // For now, we do a simplified single-pass approach
    // A full implementation would do:
    // 1. Pre-declare all top-level items across all modules
    // 2. Then analyze bodies with cross-module resolution

    for parsed in parsed_modules {
        let path_str = parsed.path.join("::");

        // Create module context entry (with scope_tree, symbol_table, items)
        project_context.add_module(module_id, parsed.path.clone());

        // Get mutable reference to the module and analyze it in place
        // Note: Cross-module resolution during analysis isn't yet supported
        // because we can't hold both mutable and immutable borrows to project_context.
        // Cross-module resolution is available after analysis via ProjectContext::resolve_path.
        if let Some(module) = project_context.get_module_mut(&path_str) {
            let mut analyzer = SemanticAnalyzer {
                module,
                current_scope: ScopeId::ROOT,
                fn_stack: Vec::new(),
                loop_stack: Vec::new(),
                generic_context_stack: Vec::new(),
                registry,
                project: None, // TODO: Enable when we implement cross-module resolution
            };

            // Use visit_file which handles both passes internally
            analyzer.visit_file(&parsed.ast);
        }
    }

    Ok(AnalyzedProject {
        context: project_context,
    })
}

// --- SemanticInfo Trait ---

/// A trait for gathering semantic information from AST types.
///
/// This trait is designed to be derived using the `#[derive(SemanticInfo)]` macro
/// from the `rydshift_derive` crate. It provides methods for introspecting
/// semantic IR types at runtime, enabling visitors and analyzers to traverse
/// the resolved AST.
///
/// # Example
///
/// ```ignore
/// use rydshift_derive::SemanticInfo;
///
/// #[derive(SemanticInfo)]
/// pub struct ResolvedExpression<'id> {
///     pub kind: ResolvedExpressionKind<'id>,
///     pub resolved_type: ResolvedType<'id>,
/// }
/// ```
pub trait SemanticInfo<'id> {
    /// Returns the type name of this node (e.g., "ResolvedExpression").
    fn type_name(&self) -> &'static str;

    /// Returns the field names for this type (for structs) or the current variant (for enums).
    fn field_names(&self) -> &'static [&'static str];

    /// Collects all `SymbolId` values contained in this node (non-recursive).
    fn symbol_ids(&self) -> Vec<SymbolId>;

    /// Collects references to all `ResolvedType` values contained in this node (non-recursive).
    fn resolved_types(&self) -> Vec<&ResolvedType<'id>>;

    /// Collects references to all child `ResolvedExpression` values (non-recursive).
    fn child_expressions(&self) -> Vec<&ResolvedExpression<'id>>;

    /// Collects references to all child `ResolvedBlock` values (non-recursive).
    fn child_blocks(&self) -> Vec<&ResolvedBlock<'id>>;

    /// Returns variant names for enums. Default implementation returns empty slice.
    fn variant_names() -> &'static [&'static str]
    where
        Self: Sized,
    {
        &[]
    }
}
