//! # Semantic Analyzer Main Module (Exhaustive & Final)
//!
//! This module contains the core logic for the semantic analysis phase.
//! It defines the `SemanticAnalyzer` struct, which traverses the `syn` AST,
//! resolves symbols and types, and builds our high-level Intermediate Representation (IR).

// --- Module Structure ---
pub mod analyze;
pub mod blocks;
pub mod context;
pub mod diagnostic;
pub mod patterns;
pub mod statements;
pub mod types;

pub use blocks::*;
pub use context::*;
pub use diagnostic::*;
pub use patterns::*;
pub use statements::*;
pub use types::*;

// --- Crates ---
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use syn::visit::Visit;

// --- Core Data Structures ---

/// Unique identifier for a module in the project.
/// This is a simple index into `ProjectContext.modules`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct ModuleId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SymbolId(pub usize);

impl SymbolId {
    /// Creates a placeholder SymbolId for standard library types.
    /// These are not registered in the symbol table.
    pub const fn stdlib_placeholder() -> Self {
        Self(usize::MAX)
    }

    /// Creates a placeholder SymbolId for the crate root.
    /// Used for `crate::` path resolution in cross-module lookups.
    pub const fn crate_root() -> Self {
        Self(usize::MAX - 1)
    }
}

/// The result of resolving a name or path.
///
/// This is the unified type for what any identifier or path resolves to,
/// enabling a single resolution entry point for the semantic analyzer.
#[derive(Debug, Clone)]
pub enum ResolvedName {
    /// A symbol in the current module's scope or symbol table.
    Symbol(SymbolId),
    /// A type from the TypeRegistry (std/core/external crates).
    Type(ResolvedType),
}

#[derive(Debug, Default)]
pub struct SymbolTable {
    symbols: HashMap<SymbolId, SymbolInfo>,
    next_id: usize,
}

impl SymbolTable {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add(&mut self, symbol_info: SymbolInfo) -> SymbolId {
        let id = SymbolId(self.next_id);
        self.next_id += 1;
        self.symbols.insert(id, symbol_info);
        id
    }
    pub fn get(&self, id: SymbolId) -> Option<&SymbolInfo> {
        self.symbols.get(&id)
    }
    pub fn get_mut(&mut self, id: SymbolId) -> Option<&mut SymbolInfo> {
        self.symbols.get_mut(&id)
    }
    /// Iterate over all symbols in the table
    pub fn iter(&self) -> impl Iterator<Item = (&SymbolId, &SymbolInfo)> {
        self.symbols.iter()
    }
}

/// A generic parameter definition with its name and trait bounds.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenericParamDef {
    pub name: String,
    pub bounds: Vec<ResolvedType>,
}

/// Type alias for backwards compatibility during migration.
/// New code should use `ModuleContext` directly.
pub type Module = ModuleContext;

/// The kind of struct (unit, tuple, or named fields).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StructKind {
    /// Unit struct: `struct Foo;`
    Unit,
    /// Tuple struct: `struct Foo(i32, String);`
    Tuple,
    /// Named fields struct: `struct Foo { x: i32 }`
    Plain,
}

impl Default for StructKind {
    fn default() -> Self {
        StructKind::Plain
    }
}

/// Represents the detailed information stored for each symbol.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SymbolInfo {
    Variable {
        name: String,
        ty: ResolvedType,
    },
    Function {
        name: String,
        signature: FunctionType,
        generics: Vec<GenericParamDef>,
        /// The name of the type this function belongs to (for impl methods)
        owner_type: Option<String>,
        /// Destructuring patterns for each parameter. If None, the parameter is a simple identifier.
        #[serde(skip)]
        param_patterns: Vec<Option<ResolvedPattern>>,
    },
    Struct {
        name: String,
        /// The kind of struct (unit, tuple, or named fields)
        #[serde(default)]
        kind: StructKind,
        fields: Vec<(String, ResolvedType)>,
        generics: Vec<GenericParamDef>,
        inherent_methods: HashMap<String, SymbolId>,
        implemented_traits: HashMap<SymbolId, ImplInfo>,
    },
    Enum {
        name: String,
        variants: HashMap<String, EnumVariant>,
        generics: Vec<GenericParamDef>,
        inherent_methods: HashMap<String, SymbolId>,
        implemented_traits: HashMap<SymbolId, ImplInfo>,
    },
    Trait {
        name: String,
        generics: Vec<GenericParamDef>,
        /// Supertraits this trait extends (e.g., `trait Foo: Bar + Baz`)
        #[serde(default)]
        supertraits: Vec<ResolvedType>,
        /// Associated types declared in the trait (e.g., `type Item;`)
        associated_types: Vec<String>,
        /// Method signatures (name -> signature)
        method_signatures: HashMap<String, FunctionType>,
    },
    TypeAlias {
        name: String,
        target: ResolvedType,
    },
    GenericParam {
        name: String,
        bounds: Vec<ResolvedType>,
    },
    /// Represents a constant (`const NAME: Type = value`).
    Constant {
        name: String,
        ty: ResolvedType,
        /// The constant's value as a string representation (if available)
        value: Option<String>,
    },
    /// Represents a `#[wasm_bindgen]` module. The code within is not translated
    /// but is compiled to WASM and imported by the generated TypeScript.
    WasmBindgenModule {
        /// Path to the WASM glue module (e.g., "./pkg/module.js")
        import_path: String,
        /// Functions exported by this module
        functions: HashMap<String, SymbolId>,
    },
    /// Represents a generic `extern` block for FFI.
    ForeignModule {
        /// ABI string (e.g., "C", "system", "Rust")
        abi: Option<String>,
        /// Functions declared in the extern block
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
        ty: ResolvedType,
        is_mutable: bool,
    },
    /// Represents an `extern crate` declaration.
    ExternCrate {
        name: String,
        alias: Option<String>,
    },
    /// Represents a trait alias (`trait Foo = Bar + Baz;`).
    TraitAlias {
        name: String,
        bounds: Vec<ResolvedType>,
        generics: Vec<GenericParamDef>,
    },
    /// Represents a C-style union definition.
    Union {
        name: String,
        fields: Vec<(String, ResolvedType)>,
        generics: Vec<GenericParamDef>,
        inherent_methods: HashMap<String, SymbolId>,
        implemented_traits: HashMap<SymbolId, ImplInfo>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImplInfo {
    pub trait_name: String,
    pub generic_bindings: HashMap<String, ResolvedType>,
    pub associated_types: HashMap<String, ResolvedType>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EnumVariant {
    Unit,
    Tuple(Vec<ResolvedType>),
    Struct(Vec<(String, ResolvedType)>),
}

// --- The Analyzer ---

pub struct SemanticAnalyzer<'a> {
    /// The project context (contains all modules and the type registry).
    pub(super) project: &'a mut ProjectContext,

    /// The path of the module currently being analyzed (e.g., "crate::utils::helpers").
    pub(super) module_path: String,

    /// Current scope ID (index into module.scope_tree).
    pub(super) current_scope: ScopeId,

    /// Stack of function contexts (return type, async, unsafe, generics, self type).
    pub(super) fn_stack: Vec<FnContext>,

    /// Stack of loop contexts (break type, label).
    pub(super) loop_stack: Vec<LoopContext>,

    /// Diagnostic collector for errors and warnings.
    pub(super) diagnostics: DiagnosticCollector,

    /// Source file path (for error reporting).
    pub(super) file_path: Option<PathBuf>,
}

// --- Module access helpers ---
impl<'a> SemanticAnalyzer<'a> {
    /// Get an immutable reference to the current module.
    pub(super) fn module(&self) -> &ModuleContext {
        self.project
            .get_module(&self.module_path)
            .expect("current module must exist in project")
    }

    /// Get a mutable reference to the current module.
    pub(super) fn module_mut(&mut self) -> &mut ModuleContext {
        self.project
            .get_module_mut(&self.module_path)
            .expect("current module must exist in project")
    }
}

// --- Diagnostic helpers ---
impl<'a> SemanticAnalyzer<'a> {
    /// Emit an error diagnostic with current context.
    pub(super) fn emit_error(&mut self, message: impl Into<String>) {
        let scope = self.module().scope_tree.get(self.current_scope);
        self.diagnostics.emit(
            Diagnostic::error(message)
                .with_file(self.file_path.clone())
                .with_module(Some(self.module_path.clone()))
                .with_scope(scope.kind),
        );
    }

    /// Emit a warning diagnostic with current context.
    pub(super) fn emit_warning(&mut self, message: impl Into<String>) {
        let scope = self.module().scope_tree.get(self.current_scope);
        self.diagnostics.emit(
            Diagnostic::warning(message)
                .with_file(self.file_path.clone())
                .with_module(Some(self.module_path.clone()))
                .with_scope(scope.kind),
        );
    }

    /// Emit a note diagnostic with current context.
    /// Notes are used to inform the user about sensible defaults applied by the compiler.
    pub(super) fn emit_note(&mut self, message: impl Into<String>) {
        let scope = self.module().scope_tree.get(self.current_scope);
        self.diagnostics.emit(
            Diagnostic::note(message)
                .with_file(self.file_path.clone())
                .with_module(Some(self.module_path.clone()))
                .with_scope(scope.kind),
        );
    }
}

// --- Function/Loop context helpers ---
impl<'a> SemanticAnalyzer<'a> {
    /// Get the current function's return type (if inside a function).
    pub(super) fn current_return_type(&self) -> Option<&ResolvedType> {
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
    pub(super) fn current_loop_break_type(&self) -> Option<&Option<ResolvedType>> {
        self.loop_stack.last().map(|l| &l.break_type)
    }

    /// Find the break type for a labeled loop.
    pub(super) fn find_loop_break_type(
        &self,
        label: Option<&str>,
    ) -> Option<&Option<ResolvedType>> {
        match label {
            Some(target_label) => self
                .loop_stack
                .iter()
                .rev()
                .find(|l| l.label.as_deref() == Some(target_label))
                .map(|l| &l.break_type),
            None => self.current_loop_break_type(),
        }
    }

    // --- Scope management helpers ---

    /// Enter a new child scope of the given kind.
    pub(super) fn enter_scope(&mut self, kind: ScopeKind) {
        let current = self.current_scope;
        let new_scope = self.module_mut().scope_tree.new_child(current, kind);
        self.current_scope = new_scope;
    }

    /// Leave the current scope, returning to the parent.
    pub(super) fn leave_scope(&mut self) {
        let current = self.current_scope;
        if let Some(parent) = self.module().scope_tree.parent(current) {
            self.current_scope = parent;
        }
    }

    /// Define a symbol in the current scope.
    /// Returns the output name (may be renamed for shadowing, e.g., "x$1").
    pub(super) fn define_in_scope(&mut self, name: String, id: SymbolId) -> String {
        let current = self.current_scope;
        self.module_mut().scope_tree.define(current, name, id)
    }

    /// Resolve a name in the current scope (walks parent chain + generic context).
    pub(super) fn resolve_in_scope(&self, name: &str) -> Option<SymbolId> {
        // Build generic context from fn_stack (all generic parameters in scope)
        let generic_context: Vec<_> = self.fn_stack.iter().map(|f| &f.generics).collect();

        // Use ScopeTree::resolve which checks both scope chain and generic context
        self.module()
            .scope_tree
            .resolve(self.current_scope, name, &generic_context)
    }

    // --- Unified Name Resolution ---

    /// Resolve a single identifier using the layered resolution chain.
    ///
    /// Resolution order:
    /// 1. Generic context (from FnContext.generics)
    /// 2. Current + parent scopes via scope_tree
    /// 3. Module-local symbols (via imports)
    /// 4. Other modules / crate root (project context)
    /// 5. Type registry (std/core)
    pub fn resolve_ident(&self, name: &str) -> Option<ResolvedName> {
        // 1-2. Check generic context + scope chain
        if let Some(sym) = self.resolve_in_scope(name) {
            return Some(ResolvedName::Symbol(sym));
        }

        // 3. Check imports Vec for explicit imports
        for import in &self.module().imports {
            if import.local_name == name
                && !import.is_glob
                && let Some(id) = import.symbol_id
            {
                return Some(ResolvedName::Symbol(id));
            }
        }

        // 4. Other modules / crate root (via project context)
        // Try to resolve as a global symbol (crate name, extern crate)
        if let Some(sym) = self.project.resolve_global(name) {
            return Some(ResolvedName::Symbol(sym));
        }

        // 5. Type registry (std/core)
        if let Some(registry) = self.project.registry.as_ref()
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
    /// For multi-segment paths, first tries project-level resolution for absolute
    /// paths (crate::, super::, self::), then falls back to local resolution.
    pub fn resolve_path(&self, segments: &[String]) -> Option<ResolvedName> {
        match segments {
            [] => None,
            [single] => self.resolve_ident(single),
            [first, rest @ ..] => {
                // Try project-level resolution for absolute paths first
                if ["crate", "super", "self"].contains(&first.as_str()) {
                    return self
                        .project
                        .resolve_path(segments)
                        .map(ResolvedName::Symbol);
                }

                // Fall back to local resolution (resolving first segment, then walking namespaces)
                let base = self.resolve_ident(first)?;
                self.resolve_path_from_base(base, rest)
            }
        }
    }

    /// Continue resolving a path from an already-resolved base.
    fn resolve_path_from_base(
        &self,
        mut base: ResolvedName,
        rest: &[String],
    ) -> Option<ResolvedName> {
        for seg in rest {
            base = match base {
                ResolvedName::Symbol(sym) => self.resolve_in_symbol_namespace(sym, seg)?,
                ResolvedName::Type(ref ty) => self.resolve_in_type_namespace(ty, seg)?,
            };
        }
        Some(base)
    }

    /// Resolve a name within a symbol's namespace (e.g., associated items).
    fn resolve_in_symbol_namespace(&self, sym: SymbolId, name: &str) -> Option<ResolvedName> {
        // Handle associated items: MyType::method, MyTrait::Assoc
        let module = self.module();
        if let Some(info) = module.symbol_table.get(sym) {
            match info {
                SymbolInfo::Struct {
                    inherent_methods, ..
                } => {
                    if let Some(&method_id) = inherent_methods.get(name) {
                        return Some(ResolvedName::Symbol(method_id));
                    }
                }
                SymbolInfo::Enum {
                    inherent_methods,
                    variants,
                    ..
                } => {
                    // Check variants first
                    if variants.contains_key(name) {
                        return Some(ResolvedName::Symbol(sym)); // Return enum itself for variant access
                    }
                    if let Some(&method_id) = inherent_methods.get(name) {
                        return Some(ResolvedName::Symbol(method_id));
                    }
                }
                SymbolInfo::Union {
                    inherent_methods, ..
                } => {
                    if let Some(&method_id) = inherent_methods.get(name) {
                        return Some(ResolvedName::Symbol(method_id));
                    }
                }
                SymbolInfo::Trait {
                    associated_types,
                    method_signatures,
                    ..
                } => {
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
                        if let Some(item_info) = module.symbol_table.get(item_id) {
                            let item_name = match item_info {
                                SymbolInfo::Function { name, .. } => Some(name.as_str()),
                                SymbolInfo::Struct { name, .. } => Some(name.as_str()),
                                SymbolInfo::Enum { name, .. } => Some(name.as_str()),
                                SymbolInfo::Trait { name, .. } => Some(name.as_str()),
                                SymbolInfo::TypeAlias { name, .. } => Some(name.as_str()),
                                SymbolInfo::Union { name, .. } => Some(name.as_str()),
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
    fn resolve_in_type_namespace(
        &self,
        ty: &ResolvedType,
        name: &str,
    ) -> Option<ResolvedName> {
        // For types from the registry, look up associated items
        if let Some(registry) = self.project.registry.as_ref() {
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

            // Try to find a nested module (e.g., std::collections::HashMap -> std::collections)
            let module_path = format!("{}::{}", type_name, name);
            if let Some(item) = registry.get_by_path(&module_path) {
                return Some(self.convert_registry_item_to_resolved_name(item));
            }
        }
        None
    }

    /// Convert a registry item to a ResolvedName.
    fn convert_registry_item_to_resolved_name(
        &self,
        item: &crate::registry::RegistryItem,
    ) -> ResolvedName {
        use crate::registry::RegistryItem;

        let named_type = match item {
            RegistryItem::Struct(s) => NamedType {
                name: s.name.clone(),
                id: SymbolId::stdlib_placeholder(),
                module: self.module().id,
            },
            RegistryItem::Enum(e) => NamedType {
                name: e.name.clone(),
                id: SymbolId::stdlib_placeholder(),
                module: self.module().id,
            },
            RegistryItem::Trait(t) => NamedType {
                name: t.name.clone(),
                id: SymbolId::stdlib_placeholder(),
                module: self.module().id,
            },
            _ => {
                return ResolvedName::Type(ResolvedType::Unknown);
            }
        };

        ResolvedName::Type(ResolvedType::Named(named_type))
    }

    // --- Function context helpers ---

    /// Enter a function context.
    pub(super) fn enter_function(
        &mut self,
        return_type: ResolvedType,
        is_async: bool,
        is_unsafe: bool,
    ) {
        self.fn_stack
            .push(FnContext::new(return_type, is_async, is_unsafe));
    }

    /// Enter a function context with self type (for impl methods).
    pub(super) fn enter_method(
        &mut self,
        return_type: ResolvedType,
        is_async: bool,
        is_unsafe: bool,
        self_type_name: String,
    ) {
        let mut frame = FnContext::new(return_type, is_async, is_unsafe);
        frame.self_type_name = Some(self_type_name);
        self.fn_stack.push(frame);
    }

    /// Leave the current function context.
    pub(super) fn leave_function(&mut self) {
        self.fn_stack.pop();
    }

    // --- Loop context helpers ---

    /// Enter a loop context.
    pub(super) fn enter_loop(
        &mut self,
        break_type: Option<ResolvedType>,
        label: Option<String>,
    ) {
        self.loop_stack.push(LoopContext::new(break_type, label));
    }

    /// Leave the current loop context.
    pub(super) fn leave_loop(&mut self) {
        self.loop_stack.pop();
    }
}

impl<'a> SemanticAnalyzer<'a> {
    // This is the new, central dispatcher for analyzing items.
    // It will call dedicated helpers from the `src/semantic/analyze/items/` directory.
    fn analyze_item(&mut self, item: &syn::Item) -> ResolvedItem {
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
            syn::Item::ExternCrate(i) => self.analyze_item_extern_crate(i),
            syn::Item::TraitAlias(i) => self.analyze_item_trait_alias(i),
            syn::Item::Union(i) => self.analyze_item_union(i),
            // Unsupported item types
            item => {
                let description = get_item_description(item);
                self.emit_warning(format!("unsupported item type: {}", description));
                self.emit_note("this item will be represented as Unknown and may not compile correctly");
                ResolvedItem::Unknown { description }
            }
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
                let id = self.module_mut().symbol_table.add(info);
                generic_scope.insert(name, id);
            }
        }
        // Store generics in current FnContext if available, otherwise create temporary storage
        if let Some(fn_ctx) = self.fn_stack.last_mut() {
            fn_ctx.generics.extend(generic_scope);
        }

        // 2. Collect bounds to resolve (to avoid borrow checker issues)
        let mut updates: Vec<(SymbolId, Vec<ResolvedType>)> = Vec::new();

        // From inline bounds: <T: Add>
        for param in &generics.params {
            if let syn::GenericParam::Type(type_param) = param
                && !type_param.bounds.is_empty()
                && let Some(id) = self
                    .fn_stack
                    .last()
                    .and_then(|f| f.generics.get(&type_param.ident.to_string()))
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
                self.module_mut().symbol_table.get_mut(id)
            {
                bounds.extend(new_bounds);
            }
        }
    }

    /// Clears generic parameters when leaving a generic scope.
    /// Note: Generics are now stored in FnContext and cleared when leaving the function.
    fn leave_generic_scope(&mut self) {
        // Generics are now stored in FnContext.generics
        // They are automatically cleared when the FnContext is popped
    }

    /// Collects generic parameters with their bounds from the current generic scope.
    /// Must be called after `enter_generic_scope`.
    pub(crate) fn collect_generic_params(
        &self,
        generics: &syn::Generics,
    ) -> Vec<GenericParamDef> {
        let current_generics = match self.fn_stack.last() {
            Some(fn_ctx) => &fn_ctx.generics,
            None => return Vec::new(),
        };

        generics
            .params
            .iter()
            .filter_map(|param| {
                if let syn::GenericParam::Type(type_param) = param {
                    let name = type_param.ident.to_string();
                    // Look up the symbol to get the resolved bounds
                    let bounds = if let Some(id) = current_generics.get(&name) {
                        if let Some(SymbolInfo::GenericParam { bounds, .. }) =
                            self.module().symbol_table.get(*id)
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
impl<'ast> Visit<'ast> for SemanticAnalyzer<'_> {
    fn visit_file(&mut self, file: &'ast syn::File) {
        // First pass: Define all top-level types (structs, enums, traits, unions) and functions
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
                syn::Item::Union(i) => {
                    self.pre_declare_union(i);
                }
                syn::Item::TraitAlias(i) => {
                    self.pre_declare_trait_alias(i);
                }
                _ => {}
            }
        }

        // Second pass: Analyze all items in detail.
        for item in &file.items {
            let analyzed = self.analyze_item(item);
            self.module_mut().items.push(analyzed);
        }
    }
}

/// Entry point for semantic analysis with an optional type registry.
///
/// The registry provides type information for external dependencies (including std/core)
/// parsed from rustdoc JSON output.
pub fn analyze_file_with_registry(
    file: &syn::File,
    registry: Option<crate::registry::TypeRegistry>,
) -> Result<ModuleContext, ()> {
    let module_id = ModuleId::default();
    let module_path = "crate".to_string();

    // Create a project context with a single module and the registry
    let mut project = ProjectContext::new();
    project.registry = registry;
    project.add_module(module_id, vec!["crate".to_string()]);

    let mut analyzer = SemanticAnalyzer {
        project: &mut project,
        module_path: module_path.clone(),
        current_scope: ScopeId::ROOT,
        fn_stack: Vec::new(),
        loop_stack: Vec::new(),
        diagnostics: DiagnosticCollector::new(),
        file_path: None, // Single-file mode doesn't have a known path
    };
    analyzer.visit_file(file);

    // Report any diagnostics
    if analyzer.diagnostics.has_any() {
        analyzer.diagnostics.report_all();
    }

    // Extract the analyzed module from the project
    Ok(project
        .modules
        .remove(&module_path)
        .expect("crate module must exist"))
}

// ============================================================================
// Project Analysis (Multi-file)
// ============================================================================

/// Result of analyzing an entire project.
///
/// Contains all analyzed modules and the project context with cross-module information.
pub struct AnalyzedProject {
    /// The project context with module map and global symbols.
    /// All analyzed modules are stored in context.modules.
    pub context: ProjectContext,
    /// All diagnostics collected during analysis.
    pub diagnostics: Vec<Diagnostic>,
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
/// let project = analyze_project(&modules, None);
/// ```
pub fn analyze_project(
    parsed_modules: &[ParsedModule],
    registry: Option<crate::registry::TypeRegistry>,
) -> AnalyzedProject {
    let mut project_context = ProjectContext::new();
    project_context.registry = registry;
    let module_id = ModuleId::default();

    // Register "crate" as a global symbol for cross-module resolution
    // This is a placeholder symbol that enables `crate::` path resolution
    project_context.register_global("crate".to_string(), SymbolId::crate_root());

    // Pass 1: Create all module entries first
    for parsed in parsed_modules {
        project_context.add_module(module_id, parsed.path.clone());
    }

    // Pass 2: Analyze each module with full project context available
    // Cross-module resolution is now enabled since we hold &mut ProjectContext
    let mut all_diagnostics = DiagnosticCollector::new();

    for parsed in parsed_modules {
        let path_str = parsed.path.join("::");

        let mut analyzer = SemanticAnalyzer {
            project: &mut project_context,
            module_path: path_str,
            current_scope: ScopeId::ROOT,
            fn_stack: Vec::new(),
            loop_stack: Vec::new(),
            diagnostics: DiagnosticCollector::new(),
            file_path: Some(parsed.file_path.clone()),
        };

        // Use visit_file which handles both passes internally
        analyzer.visit_file(&parsed.ast);

        // Collect diagnostics from this module
        all_diagnostics.merge(&mut analyzer.diagnostics);
    }

    // Validate imports across all modules
    validate_imports(&project_context, &mut all_diagnostics);

    // Take diagnostics and include them in the result
    // The caller is responsible for reporting or generating reports
    let diagnostics = all_diagnostics.take();

    AnalyzedProject {
        context: project_context,
        diagnostics,
    }
}

/// Get a human-readable description of a syn::Item for diagnostics.
fn get_item_description(item: &syn::Item) -> String {
    match item {
        syn::Item::Const(i) => format!("const `{}`", i.ident),
        syn::Item::Enum(i) => format!("enum `{}`", i.ident),
        syn::Item::ExternCrate(i) => format!("extern crate `{}`", i.ident),
        syn::Item::Fn(i) => format!("fn `{}`", i.sig.ident),
        syn::Item::ForeignMod(_) => "extern block".to_string(),
        syn::Item::Impl(_) => "impl block".to_string(),
        syn::Item::Macro(i) => i
            .ident
            .as_ref()
            .map(|id| format!("macro `{}`", id))
            .unwrap_or_else(|| "macro invocation".to_string()),
        syn::Item::Mod(i) => format!("mod `{}`", i.ident),
        syn::Item::Static(i) => format!("static `{}`", i.ident),
        syn::Item::Struct(i) => format!("struct `{}`", i.ident),
        syn::Item::Trait(i) => format!("trait `{}`", i.ident),
        syn::Item::TraitAlias(i) => format!("trait alias `{}`", i.ident),
        syn::Item::Type(i) => format!("type `{}`", i.ident),
        syn::Item::Union(i) => format!("union `{}`", i.ident),
        syn::Item::Use(_) => "use declaration".to_string(),
        syn::Item::Verbatim(_) => "verbatim tokens".to_string(),
        _ => "unknown item".to_string(),
    }
}

/// This checks each module's imports and emits warnings for any that couldn't
/// be resolved during analysis. Glob imports (`use foo::*`) are skipped since
/// they require runtime expansion.
fn validate_imports(project: &ProjectContext, diagnostics: &mut DiagnosticCollector) {
    for (_path, module) in project.modules_in_order() {
        for import in &module.imports {
            // Skip glob imports - they're handled separately
            if import.is_glob {
                continue;
            }

            // Check if the import was resolved
            if import.symbol_id.is_none() {
                diagnostics.emit(
                    Diagnostic::warning(format!("Unresolved import: {}", import.path.join("::")))
                        .with_module(Some(module.name.clone())),
                );
            }
        }
    }
}
