// --- Crates ---
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use surrealdb_types::{Error as SurrealError, Kind, SurrealValue, Value, kind};
use syn::visit::Visit;

// Import context types from semantic module
use crate::semantic::{
    Diagnostic, DiagnosticCollector, FnContext, LoopContext, ModuleContext, ParsedModule,
    ProjectContext, ResolvedItem, ResolvedPattern, ScopeId, ScopeKind,
};

// --- Core Data Structures ---

/// Unique identifier for a module in the project.
/// This is a simple index into `ProjectContext.modules`.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, SurrealValue,
)]
pub struct ModuleId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, SurrealValue)]
pub struct SymbolId(pub usize);

impl SymbolId {
    /// Creates a placeholder SymbolId for standard library types.
    /// These are not registered in the symbol table.
    ///
    /// Uses `i64::MAX` (not `usize::MAX`) so the value round-trips through
    /// SurrealDB, which stores integers as `i64`. `usize::MAX` would overflow
    /// and come back as `-1`, breaking deserialization.
    pub const fn stdlib_placeholder() -> Self {
        Self(i64::MAX as usize)
    }

    /// Creates a placeholder SymbolId for the crate root.
    /// Used for `crate::` path resolution in cross-module lookups.
    pub const fn crate_root() -> Self {
        Self(i64::MAX as usize - 1)
    }
}

// =============================================================================
// Resolved Types (IR for type representations)
// =============================================================================

/// Represents a primitive type that has a direct mapping to TypeScript.
/// We differentiate between number and bigint to handle JavaScript's
/// limitations with large integers.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, SurrealValue)]
pub enum PrimitiveType {
    String,
    Char,
    Bool,
    Number, // Corresponds to f32, f64, and integers up to 2^53 - 1
    BigInt, // Corresponds to i64, u64, i128, u128
}

/// Represents the semantics of a dereference operation in Rust.
/// This allows the code generator to emit the correct JavaScript for
/// different dereference contexts (Copy types, moves, borrows, etc.).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, SurrealValue)]
pub enum DereferenceSemantics {
    /// The dereference creates a bitwise copy (for Copy types).
    /// In JS, this means creating a new object: `{ ...self }` for structs.
    Copy,
    /// The dereference transfers ownership (move semantics).
    /// In JS, this just accesses the value since JS doesn't track ownership.
    Move,
}

/// Represents a user-defined named type, such as a struct, enum, or union.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, SurrealValue)]
pub struct NamedType {
    /// The name of the type (e.g., "User", "Message").
    pub name: String,
    /// The unique ID linking to this type's definition in the symbol table.
    pub id: SymbolId,
    /// The module where this type was defined.
    pub module: ModuleId,
}

/// Represents a generic type, like `Vec<T>` or `Option<T>`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, SurrealValue)]
pub struct GenericType {
    /// The base named type (e.g., `Vec`, `Option`, `Matrix`).
    pub base: Box<NamedType>,
    /// The list of generic lifetime, type, and const parameters.
    pub params: Vec<GenericParam>,
}

/// Represents a single generic parameter.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, SurrealValue)]
pub enum GenericParam {
    Type(ResolvedType),
    // Lifetimes are erased during compilation to TypeScript, but we
    // might need to track them for correctness checks.
    Lifetime(String),
    // Const generics are also erased, but their values might be needed
    // for certain translations.
    Const(u64),
}

/// Represents a reference type, like `&str` or `&mut User`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, SurrealValue)]
pub struct ReferenceType {
    /// The type being referred to.
    pub element_type: Box<ResolvedType>,
    /// Whether the reference is mutable (`&mut`).
    pub is_mutable: bool,
    // The lifetime is tracked for analysis but erased at codegen.
    pub lifetime: Option<String>,
}

/// Represents a function pointer type, e.g., `fn(i32) -> bool`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, SurrealValue)]
pub struct FunctionType {
    pub param_names: Vec<String>,
    pub param_types: Vec<ResolvedType>,
    pub return_type: Box<ResolvedType>,
}

/// The core enum representing a fully resolved type in our IR.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, SurrealValue)]
pub enum ResolvedType {
    Primitive(PrimitiveType),
    Named(NamedType),
    Generic(GenericType),
    Tuple(Vec<ResolvedType>),
    Reference(ReferenceType),
    Function(FunctionType),
    /// A fixed-size array, e.g., `[i32; 10]`.
    Array {
        element_type: Box<ResolvedType>,
        length: usize,
    },
    /// A dynamically-sized slice, e.g., `&[i32]`.
    Slice(Box<ResolvedType>),
    /// The unit type `()`, which maps to `void`.
    Unit,
    /// The never type `!`, which indicates a function that never returns.
    Never,
    /// Represents a type that could not be resolved. This is useful for
    /// error handling, allowing the compiler to continue analysis even
    /// if it encounters an unknown type.
    Unknown,
    /// A qualified associated type like `C::Item` where `C` is a generic parameter
    /// bound to a trait with associated type `Item`. Compiles to `C["Item"]` in TypeScript.
    QualifiedAssociatedType {
        /// The generic parameter name (e.g., "C")
        generic_name: String,
        /// The associated type name (e.g., "Item")
        assoc_type_name: String,
    },
}

// =============================================================================
// Symbol Resolution
// =============================================================================

/// The result of resolving a name or path.
///
/// This is the unified type for what any identifier or path resolves to,
/// enabling a single resolution entry point for the semantic analyzer.
#[derive(Debug, Clone)]
pub enum ResolvedName {
    /// A symbol in the current module's scope or symbol table.
    Symbol(SymbolId),
    /// A type from the database (std/core/external crates).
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
#[derive(Debug, Clone, Serialize, Deserialize, SurrealValue)]
pub struct GenericParamDef {
    pub name: String,
    pub bounds: Vec<ResolvedType>,
}

/// The kind of struct (unit, tuple, or named fields).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, SurrealValue)]
pub enum StructKind {
    /// Unit struct: `struct Foo;`
    Unit,
    /// Tuple struct: `struct Foo(i32, String);`
    Tuple,
    /// Named fields struct: `struct Foo { x: i32 }`
    #[default]
    Plain,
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
        /// Whether this is an async function
        #[serde(default)]
        is_async: bool,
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
        /// In declaration order, which fixes discriminants and derived ordering.
        variants: IndexMap<String, EnumVariant>,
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
        method_signatures: IndexMap<String, FunctionType>,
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
        functions: IndexMap<String, SymbolId>,
    },
    /// Represents a generic `extern` block for FFI.
    ForeignModule {
        /// ABI string (e.g., "C", "system", "Rust")
        abi: Option<String>,
        /// Functions declared in the extern block
        functions: IndexMap<String, SymbolId>,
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

impl SymbolInfo {
    /// Get the name of this symbol, if it has one.
    pub fn name(&self) -> Option<&str> {
        match self {
            SymbolInfo::Variable { name, .. } => Some(name),
            SymbolInfo::Function { name, .. } => Some(name),
            SymbolInfo::Struct { name, .. } => Some(name),
            SymbolInfo::Enum { name, .. } => Some(name),
            SymbolInfo::Trait { name, .. } => Some(name),
            SymbolInfo::TypeAlias { name, .. } => Some(name),
            SymbolInfo::GenericParam { name, .. } => Some(name),
            SymbolInfo::Constant { name, .. } => Some(name),
            SymbolInfo::WasmBindgenModule { .. } => None,
            SymbolInfo::ForeignModule { .. } => None,
            SymbolInfo::Module { name, .. } => Some(name),
            SymbolInfo::Static { name, .. } => Some(name),
            SymbolInfo::ExternCrate { name, .. } => Some(name),
            SymbolInfo::TraitAlias { name, .. } => Some(name),
            SymbolInfo::Union { name, .. } => Some(name),
        }
    }

    /// Check if this symbol is a type definition (struct, enum, trait, type alias, union).
    pub fn is_type(&self) -> bool {
        matches!(
            self,
            SymbolInfo::Struct { .. }
                | SymbolInfo::Enum { .. }
                | SymbolInfo::Trait { .. }
                | SymbolInfo::TypeAlias { .. }
                | SymbolInfo::Union { .. }
        )
    }

    /// Check if this symbol is a callable (function or method).
    pub fn is_callable(&self) -> bool {
        matches!(self, SymbolInfo::Function { .. })
            || matches!(
                self,
                SymbolInfo::Variable {
                    ty: ResolvedType::Function(_),
                    ..
                }
            )
    }

    /// Get the function signature if this is a function.
    pub fn as_function(&self) -> Option<&FunctionType> {
        match self {
            SymbolInfo::Function { signature, .. } => Some(signature),
            _ => None,
        }
    }

    /// Get the method with the given name from a type's inherent methods.
    pub fn get_inherent_method(&self, method_name: &str) -> Option<SymbolId> {
        match self {
            SymbolInfo::Struct {
                inherent_methods, ..
            } => inherent_methods.get(method_name).copied(),
            SymbolInfo::Enum {
                inherent_methods, ..
            } => inherent_methods.get(method_name).copied(),
            SymbolInfo::Union {
                inherent_methods, ..
            } => inherent_methods.get(method_name).copied(),
            _ => None,
        }
    }
}

/// Manual SurrealValue impl for SymbolInfo because:
/// - `param_patterns` must be skipped (not stored in DB)
/// - `implemented_traits` uses `HashMap<SymbolId, ImplInfo>` (SurrealValue only supports String keys)
impl SurrealValue for SymbolInfo {
    fn kind_of() -> Kind {
        kind!(any)
    }

    fn into_value(self) -> Value {
        // Store as a JSON string: SymbolInfo is a complex 15-variant enum with
        // #[serde(skip)] fields and HashMap<SymbolId, _> keys that SurrealValue can't derive.
        let json_str = serde_json::to_string(&self)
            .expect("SymbolInfo map keys are strings or integer ids, so JSON encoding cannot fail");
        json_str.into_value()
    }

    fn from_value(value: Value) -> Result<Self, SurrealError> {
        let json_str = String::from_value(value)?;
        serde_json::from_str(&json_str)
            .map_err(|e| SurrealError::serialization(format!("SymbolInfo: {e}"), None))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, SurrealValue)]
pub struct ImplInfo {
    pub trait_name: String,
    pub generic_bindings: HashMap<String, ResolvedType>,
    pub associated_types: HashMap<String, ResolvedType>,
}

#[derive(Debug, Clone, Serialize, Deserialize, SurrealValue)]
pub enum EnumVariant {
    Unit,
    Tuple(Vec<ResolvedType>),
    Struct(Vec<(String, ResolvedType)>),
}

// --- The Analyzer ---

pub struct SemanticAnalyzer<'a> {
    /// The project context (contains all modules and the type registry).
    pub(crate) project: &'a mut ProjectContext,

    /// The path of the module currently being analyzed (e.g., "crate::utils::helpers").
    pub(crate) module_path: String,

    /// Current scope ID (index into module.scope_tree).
    pub(crate) current_scope: ScopeId,

    /// Stack of function contexts (return type, async, unsafe, generics, self type).
    pub(crate) fn_stack: Vec<FnContext>,

    /// Stack of loop contexts (break type, label).
    pub(crate) loop_stack: Vec<LoopContext>,

    /// Diagnostic collector for errors and warnings.
    pub(crate) diagnostics: DiagnosticCollector,

    /// Source file path (for error reporting).
    pub(crate) file_path: Option<PathBuf>,
}

// --- Module access helpers ---
impl<'a> SemanticAnalyzer<'a> {
    /// Get an immutable reference to the current module.
    pub(crate) fn module(&self) -> &ModuleContext {
        self.project
            .get_module(&self.module_path)
            .expect("current module must exist in project")
    }

    /// Get a mutable reference to the current module.
    pub(crate) fn module_mut(&mut self) -> &mut ModuleContext {
        self.project
            .get_module_mut(&self.module_path)
            .expect("current module must exist in project")
    }
}

// --- Diagnostic helpers ---
impl<'a> SemanticAnalyzer<'a> {
    /// Emit an error diagnostic with current context.
    pub(crate) fn emit_error(&mut self, message: impl Into<String>) {
        let scope = self.module().scope_tree.get(self.current_scope);
        self.diagnostics.emit(
            Diagnostic::error(message)
                .with_file(self.file_path.clone())
                .with_module(Some(self.module_path.clone()))
                .with_scope(scope.kind),
        );
    }

    /// Emit a warning diagnostic with current context.
    pub(crate) fn emit_warning(&mut self, message: impl Into<String>) {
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
    pub(crate) fn emit_note(&mut self, message: impl Into<String>) {
        let scope = self.module().scope_tree.get(self.current_scope);
        self.diagnostics.emit(
            Diagnostic::note(message)
                .with_file(self.file_path.clone())
                .with_module(Some(self.module_path.clone()))
                .with_scope(scope.kind),
        );
    }
}

/// A failed registry read degrades to "not found" so analysis can continue; the cause is logged.
fn registry_read<T>(result: Result<T, super::RegistryError>) -> Option<T> {
    result
        .map_err(|error| eprintln!("Note: registry lookup failed: {error}"))
        .ok()
}

// --- DB-based resolution helpers ---
impl<'a> SemanticAnalyzer<'a> {
    /// Resolve a symbol by name from the database (std/core tables).
    pub(crate) fn resolve_from_db(&self, name: &str) -> Option<SymbolInfo> {
        let db = self.project.db.as_ref()?;
        for table in &["std", "core"] {
            if let Some(symbols) = registry_read(db.get_symbols_by_name(table, name))
                && let Some(symbol) = symbols.into_iter().next()
            {
                return Some(symbol);
            }
        }
        None
    }

    /// Resolve a symbol by full path from the database.
    pub(crate) fn resolve_from_db_by_path(&self, path: &str) -> Option<SymbolInfo> {
        let db = self.project.db.as_ref()?;
        for table in &["std", "core"] {
            if let Some(Some(symbol)) = registry_read(db.get_symbol_by_path(table, path)) {
                return Some(symbol);
            }
        }
        None
    }

    /// Find a method on a type from the database.
    pub(crate) fn find_method_from_db(
        &self,
        type_path: &str,
        method_name: &str,
    ) -> Option<SymbolInfo> {
        let db = self.project.db.as_ref()?;
        registry_read(db.find_method_in_stdlib(type_path, method_name)).flatten()
    }

    /// Check if a type implements a trait using the registry database.
    pub(crate) fn type_implements_trait_in_db(&self, type_path: &str, trait_path: &str) -> bool {
        let db = match self.project.db.as_ref() {
            Some(db) => db,
            None => return false,
        };

        for table in &["std", "core"] {
            for expanded_path in expand_trait_paths(trait_path) {
                if registry_read(db.implements_trait(table, type_path, &expanded_path))
                    == Some(true)
                {
                    return true;
                }
            }
        }

        false
    }

    /// Get trait implementation info from the registry database.
    pub(crate) fn get_trait_impl_from_db(
        &self,
        type_path: &str,
        trait_path: &str,
    ) -> Option<ImplInfo> {
        let db = self.project.db.as_ref()?;

        for table in &["std", "core"] {
            for expanded_path in expand_trait_paths(trait_path) {
                if let Some(Some(impl_info)) =
                    registry_read(db.get_impl(table, type_path, &expanded_path))
                {
                    return Some(impl_info);
                }
            }
        }

        None
    }

    /// Convert a SymbolInfo to a ResolvedName.
    pub(crate) fn symbol_info_to_resolved_name(&self, symbol: &SymbolInfo) -> ResolvedName {
        let named_type = match symbol {
            SymbolInfo::Struct { name, .. } => NamedType {
                name: name.clone(),
                id: SymbolId::stdlib_placeholder(),
                module: self.module().id,
            },
            SymbolInfo::Enum { name, .. } => NamedType {
                name: name.clone(),
                id: SymbolId::stdlib_placeholder(),
                module: self.module().id,
            },
            SymbolInfo::Trait { name, .. } => NamedType {
                name: name.clone(),
                id: SymbolId::stdlib_placeholder(),
                module: self.module().id,
            },
            SymbolInfo::TypeAlias { name, .. } => NamedType {
                name: name.clone(),
                id: SymbolId::stdlib_placeholder(),
                module: self.module().id,
            },
            SymbolInfo::Union { name, .. } => NamedType {
                name: name.clone(),
                id: SymbolId::stdlib_placeholder(),
                module: self.module().id,
            },
            _ => {
                return ResolvedName::Type(ResolvedType::Unknown);
            }
        };

        ResolvedName::Type(ResolvedType::Named(named_type))
    }
}

// --- Function/Loop context helpers ---
impl<'a> SemanticAnalyzer<'a> {
    /// Get the current function's return type (if inside a function).
    pub(crate) fn current_return_type(&self) -> Option<&ResolvedType> {
        self.fn_stack.last().map(|f| &f.return_type)
    }

    /// Check if we're in an async context.
    pub(crate) fn is_async_context(&self) -> bool {
        self.fn_stack.last().map(|f| f.is_async).unwrap_or(false)
    }

    /// Check if we're in an unsafe context.
    pub(crate) fn is_unsafe_context(&self) -> bool {
        self.fn_stack.last().map(|f| f.is_unsafe).unwrap_or(false)
    }

    /// Get the current Self type name (if inside an impl).
    pub(crate) fn current_self_type_name(&self) -> Option<&str> {
        self.fn_stack
            .iter()
            .rev()
            .find_map(|f| f.self_type_name.as_deref())
    }

    /// Get the current loop's break type (if inside a loop).
    pub(crate) fn current_loop_break_type(&self) -> Option<&Option<ResolvedType>> {
        self.loop_stack.last().map(|l| &l.break_type)
    }

    /// Find the break type for a labeled loop.
    pub(crate) fn find_loop_break_type(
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
    pub(crate) fn enter_scope(&mut self, kind: ScopeKind) {
        let current = self.current_scope;
        let new_scope = self.module_mut().scope_tree.new_child(current, kind);
        self.current_scope = new_scope;
    }

    /// Leave the current scope, returning to the parent.
    pub(crate) fn leave_scope(&mut self) {
        let current = self.current_scope;
        if let Some(parent) = self.module().scope_tree.parent(current) {
            self.current_scope = parent;
        }
    }

    /// Define a symbol in the current scope.
    /// Returns the output name (may be renamed for shadowing, e.g., "x$1").
    pub(crate) fn define_in_scope(&mut self, name: String, id: SymbolId) -> String {
        let current = self.current_scope;
        self.module_mut().scope_tree.define(current, name, id)
    }

    /// Resolve a name in the current scope (walks parent chain + generic context).
    pub(crate) fn resolve_in_scope(&self, name: &str) -> Option<SymbolId> {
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

        // 5. Database (std/core) - unified symbol storage
        if let Some(symbol) = self.resolve_from_db(name) {
            return Some(self.symbol_info_to_resolved_name(&symbol));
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

    /// Resolve a name within a type's namespace (for external types from DB).
    fn resolve_in_type_namespace(&self, ty: &ResolvedType, name: &str) -> Option<ResolvedName> {
        let type_name = match ty {
            ResolvedType::Named(named) => &named.name,
            ResolvedType::Generic(generic) => &generic.base.name,
            _ => return None,
        };

        // Try database (unified symbol storage)
        if self.find_method_from_db(type_name, name).is_some() {
            return Some(ResolvedName::Type(ty.clone()));
        }

        // Try to find a nested module in DB
        let module_path = format!("{}::{}", type_name, name);
        if let Some(symbol) = self.resolve_from_db_by_path(&module_path) {
            return Some(self.symbol_info_to_resolved_name(&symbol));
        }

        None
    }

    // --- Function context helpers ---

    /// Enter a function context.
    pub(crate) fn enter_function(
        &mut self,
        return_type: ResolvedType,
        is_async: bool,
        is_unsafe: bool,
    ) {
        self.fn_stack
            .push(FnContext::new(return_type, is_async, is_unsafe));
    }

    /// Enter a function context with self type (for impl methods).
    pub(crate) fn enter_method(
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
    pub(crate) fn leave_function(&mut self) {
        self.fn_stack.pop();
    }

    // --- Loop context helpers ---

    /// Enter a loop context.
    pub(crate) fn enter_loop(&mut self, break_type: Option<ResolvedType>, label: Option<String>) {
        self.loop_stack.push(LoopContext::new(break_type, label));
    }

    /// Leave the current loop context.
    pub(crate) fn leave_loop(&mut self) {
        self.loop_stack.pop();
    }
}

impl<'a> SemanticAnalyzer<'a> {
    // This is the new, central dispatcher for analyzing items.
    // It will call dedicated helpers from the `src/semantic/analyze/items/` directory.
    pub(crate) fn analyze_item(&mut self, item: &syn::Item) -> ResolvedItem {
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
                self.emit_note(
                    "this item will be represented as Unknown and may not compile correctly",
                );
                ResolvedItem::Unknown { description }
            }
        }
    }

    // --- Context Management & Resolution ---

    /// Pushes a new generic context onto the stack when entering a generic scope.
    pub(crate) fn enter_generic_scope(&mut self, generics: &syn::Generics) {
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
    pub(crate) fn leave_generic_scope(&mut self) {
        // Generics are now stored in FnContext.generics
        // They are automatically cleared when the FnContext is popped
    }

    /// Collects generic parameters with their bounds from the current generic scope.
    /// Must be called after `enter_generic_scope`.
    pub(crate) fn collect_generic_params(&self, generics: &syn::Generics) -> Vec<GenericParamDef> {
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
        let trace = std::env::var("RYDSHIFT_TRACE").is_ok();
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
        for (idx, item) in file.items.iter().enumerate() {
            let item_start = std::time::Instant::now();
            let analyzed = self.analyze_item(item);
            self.module_mut().items.push(analyzed);
            if trace {
                let elapsed = item_start.elapsed();
                if elapsed.as_millis() > 50 {
                    eprintln!(
                        "[trace]     item[{}] {}: {:?}",
                        idx,
                        item_kind_label(item),
                        elapsed
                    );
                }
            }
        }
    }
}

fn item_kind_label(item: &syn::Item) -> String {
    match item {
        syn::Item::Const(i) => format!("const {}", i.ident),
        syn::Item::Enum(i) => format!("enum {}", i.ident),
        syn::Item::ExternCrate(i) => format!("extern crate {}", i.ident),
        syn::Item::Fn(i) => format!("fn {}", i.sig.ident),
        syn::Item::ForeignMod(_) => "extern".into(),
        syn::Item::Impl(i) => {
            let target = match &*i.self_ty {
                syn::Type::Path(p) => p
                    .path
                    .segments
                    .last()
                    .map(|s| s.ident.to_string())
                    .unwrap_or_default(),
                _ => "?".into(),
            };
            if let Some((_, trait_path, _)) = &i.trait_ {
                let tname = trait_path
                    .segments
                    .last()
                    .map(|s| s.ident.to_string())
                    .unwrap_or_default();
                format!("impl {} for {}", tname, target)
            } else {
                format!("impl {}", target)
            }
        }
        syn::Item::Macro(_) => "macro".into(),
        syn::Item::Mod(i) => format!("mod {}", i.ident),
        syn::Item::Static(i) => format!("static {}", i.ident),
        syn::Item::Struct(i) => format!("struct {}", i.ident),
        syn::Item::Trait(i) => format!("trait {}", i.ident),
        syn::Item::TraitAlias(i) => format!("trait alias {}", i.ident),
        syn::Item::Type(i) => format!("type {}", i.ident),
        syn::Item::Union(i) => format!("union {}", i.ident),
        syn::Item::Use(_) => "use".into(),
        syn::Item::Verbatim(_) => "verbatim".into(),
        _ => "<unknown>".into(),
    }
}

/// Entry point for semantic analysis of a single file.
///
/// External type information (std/core) is resolved via the database if available.
pub fn analyze_file(file: &syn::File) -> Result<ModuleContext, ()> {
    let trace = std::env::var("RYDSHIFT_TRACE").is_ok();
    let module_id = ModuleId::default();
    let module_path = "crate".to_string();

    // Create a project context with a single module
    let mut project = ProjectContext::new();
    project.add_module(module_id, vec!["crate".to_string()]);

    // Initialize database and load stdlib (best-effort, don't fail if unavailable)
    let stdlib_start = std::time::Instant::now();
    initialize_stdlib_db(&mut project, trace);
    if trace {
        eprintln!("[trace]   stdlib_init: {:?}", stdlib_start.elapsed());
    }

    let mut analyzer = SemanticAnalyzer {
        project: &mut project,
        module_path: module_path.clone(),
        current_scope: ScopeId::ROOT,
        fn_stack: Vec::new(),
        loop_stack: Vec::new(),
        diagnostics: DiagnosticCollector::new(),
        file_path: None, // Single-file mode doesn't have a known path
    };
    let visit_start = std::time::Instant::now();
    analyzer.visit_file(file);
    if trace {
        eprintln!("[trace]   visit_file: {:?}", visit_start.elapsed());
    }

    // Report any diagnostics
    if analyzer.diagnostics.has_any() {
        analyzer.diagnostics.report_all();
    }
    close_stdlib_db(&mut project);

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
/// External type information (std/core) is resolved via the database if available.
///
/// # Arguments
/// * `parsed_modules` - Pre-parsed modules (use `ParsedModule::new()` to create)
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
/// let project = analyze_project(&modules);
/// ```
pub fn analyze_project(parsed_modules: &[ParsedModule]) -> AnalyzedProject {
    let mut project_context = ProjectContext::new();
    let module_id = ModuleId::default();

    // Register "crate" as a global symbol for cross-module resolution
    // This is a placeholder symbol that enables `crate::` path resolution
    project_context.register_global("crate".to_string(), SymbolId::crate_root());

    // Initialize database and load stdlib (best-effort, don't fail if unavailable)
    initialize_stdlib_db(
        &mut project_context,
        std::env::var("RYDSHIFT_TRACE").is_ok(),
    );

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
    close_stdlib_db(&mut project_context);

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

/// Expand a trait path to multiple possible fully-qualified paths.
///
/// Given a simple trait name like "Iterator", returns variations with
/// common standard library module prefixes (std::iter, core::iter, etc.).
fn expand_trait_paths(trait_path: &str) -> Vec<String> {
    vec![
        trait_path.to_string(),
        format!("std::iter::{}", trait_path),
        format!("core::iter::{}", trait_path),
        format!("std::ops::{}", trait_path),
        format!("core::ops::{}", trait_path),
    ]
}

/// Initialize the stdlib database for a project context.
///
/// This opens the database and loads standard library symbols.
/// Failures are logged but don't prevent compilation (best-effort).
fn initialize_stdlib_db(project: &mut ProjectContext, trace: bool) {
    use super::db::RydshiftDb;
    use super::stdlib::StdlibRegistry;

    // Use a default project path for the database
    let project_path = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));

    let open_start = std::time::Instant::now();
    let db = match RydshiftDb::open_default(&project_path) {
        Ok(db) => db,
        Err(e) => {
            eprintln!("Note: Could not open registry database: {}", e);
            return;
        }
    };

    if trace {
        eprintln!("[trace]     db_open: {:?}", open_start.elapsed());
    }

    // Reloads only when the cached tables were built from different rustdoc JSON.
    // Compilation continues without stdlib types on failure; basic resolution still works.
    let load_start = std::time::Instant::now();
    if let Err(error) = StdlibRegistry::load_to_db(&db) {
        eprintln!("Note: Could not load stdlib registry: {error}");
    }
    if trace {
        eprintln!("[trace]     stdlib_load: {:?}", load_start.elapsed());
    }

    // Stdlib symbols are not preloaded into memory: the on-demand DB query path is
    // memoized in `RydshiftDb::cache`, so callers pay only for what they look up.
    project.db = Some(db);
}

/// Close the registry once analysis is done so SurrealKV flushes its memtable;
/// otherwise every run replays the whole write-ahead log on open.
fn close_stdlib_db(project: &mut ProjectContext) {
    if let Some(db) = project.db.take()
        && let Err(error) = db.close()
    {
        eprintln!("Note: Could not close registry database: {error}");
    }
}

// =============================================================================
// Unit Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // =========================================================================
    // SymbolId tests
    // =========================================================================

    #[test]
    fn test_symbol_id_stdlib_placeholder() {
        assert_eq!(SymbolId::stdlib_placeholder(), SymbolId(i64::MAX as usize));
    }

    #[test]
    fn test_symbol_id_crate_root() {
        assert_eq!(SymbolId::crate_root(), SymbolId(i64::MAX as usize - 1));
    }

    #[test]
    fn test_symbol_id_placeholder_distinct() {
        // stdlib_placeholder and crate_root should be different
        assert_ne!(SymbolId::stdlib_placeholder(), SymbolId::crate_root());
    }

    #[test]
    fn test_symbol_id_equality() {
        assert_eq!(SymbolId(42), SymbolId(42));
        assert_ne!(SymbolId(1), SymbolId(2));
    }

    #[test]
    fn test_symbol_id_hash() {
        use std::collections::HashSet;
        let mut set = HashSet::new();
        set.insert(SymbolId(1));
        set.insert(SymbolId(1)); // duplicate
        set.insert(SymbolId(2));
        assert_eq!(set.len(), 2);
    }

    #[test]
    fn test_symbol_id_copy() {
        let id = SymbolId(5);
        let id2 = id; // Copy
        assert_eq!(id, id2);
    }

    // =========================================================================
    // ModuleId tests
    // =========================================================================

    #[test]
    fn test_module_id_default() {
        assert_eq!(ModuleId::default(), ModuleId(0));
    }

    #[test]
    fn test_module_id_equality() {
        assert_eq!(ModuleId(1), ModuleId(1));
        assert_ne!(ModuleId(1), ModuleId(2));
    }

    // =========================================================================
    // PrimitiveType tests
    // =========================================================================

    #[test]
    fn test_primitive_type_equality() {
        assert_eq!(PrimitiveType::String, PrimitiveType::String);
        assert_eq!(PrimitiveType::Char, PrimitiveType::Char);
        assert_eq!(PrimitiveType::Bool, PrimitiveType::Bool);
        assert_eq!(PrimitiveType::Number, PrimitiveType::Number);
        assert_eq!(PrimitiveType::BigInt, PrimitiveType::BigInt);
    }

    #[test]
    fn test_primitive_type_inequality() {
        assert_ne!(PrimitiveType::String, PrimitiveType::Number);
        assert_ne!(PrimitiveType::Number, PrimitiveType::BigInt);
    }

    #[test]
    fn test_primitive_type_serialization() {
        let prim = PrimitiveType::Number;
        let json = serde_json::to_string(&prim).unwrap();
        let deserialized: PrimitiveType = serde_json::from_str(&json).unwrap();
        assert_eq!(prim, deserialized);
    }

    // =========================================================================
    // ResolvedType tests
    // =========================================================================

    #[test]
    fn test_resolved_type_primitive() {
        let ty = ResolvedType::Primitive(PrimitiveType::String);
        assert!(matches!(ty, ResolvedType::Primitive(PrimitiveType::String)));
    }

    #[test]
    fn test_resolved_type_unit() {
        let ty = ResolvedType::Unit;
        assert!(matches!(ty, ResolvedType::Unit));
    }

    #[test]
    fn test_resolved_type_never() {
        let ty = ResolvedType::Never;
        assert!(matches!(ty, ResolvedType::Never));
    }

    #[test]
    fn test_resolved_type_unknown() {
        let ty = ResolvedType::Unknown;
        assert!(matches!(ty, ResolvedType::Unknown));
    }

    #[test]
    fn test_resolved_type_tuple_empty() {
        let ty = ResolvedType::Tuple(vec![]);
        assert!(matches!(ty, ResolvedType::Tuple(v) if v.is_empty()));
    }

    #[test]
    fn test_resolved_type_tuple_multiple() {
        let ty = ResolvedType::Tuple(vec![
            ResolvedType::Primitive(PrimitiveType::Number),
            ResolvedType::Primitive(PrimitiveType::String),
        ]);
        if let ResolvedType::Tuple(elements) = ty {
            assert_eq!(elements.len(), 2);
        } else {
            panic!("Expected Tuple");
        }
    }

    #[test]
    fn test_resolved_type_array() {
        let ty = ResolvedType::Array {
            element_type: Box::new(ResolvedType::Primitive(PrimitiveType::Number)),
            length: 10,
        };
        if let ResolvedType::Array { length, .. } = ty {
            assert_eq!(length, 10);
        } else {
            panic!("Expected Array");
        }
    }

    #[test]
    fn test_resolved_type_slice() {
        let ty = ResolvedType::Slice(Box::new(ResolvedType::Primitive(PrimitiveType::Number)));
        assert!(matches!(ty, ResolvedType::Slice(_)));
    }

    #[test]
    fn test_resolved_type_reference_immutable() {
        let ty = ResolvedType::Reference(ReferenceType {
            element_type: Box::new(ResolvedType::Primitive(PrimitiveType::String)),
            is_mutable: false,
            lifetime: None,
        });
        if let ResolvedType::Reference(ref_ty) = ty {
            assert!(!ref_ty.is_mutable);
            assert!(ref_ty.lifetime.is_none());
        } else {
            panic!("Expected Reference");
        }
    }

    #[test]
    fn test_resolved_type_reference_mutable() {
        let ty = ResolvedType::Reference(ReferenceType {
            element_type: Box::new(ResolvedType::Primitive(PrimitiveType::String)),
            is_mutable: true,
            lifetime: Some("'a".to_string()),
        });
        if let ResolvedType::Reference(ref_ty) = ty {
            assert!(ref_ty.is_mutable);
            assert_eq!(ref_ty.lifetime, Some("'a".to_string()));
        } else {
            panic!("Expected Reference");
        }
    }

    #[test]
    fn test_resolved_type_qualified_associated_type() {
        let ty = ResolvedType::QualifiedAssociatedType {
            generic_name: "C".to_string(),
            assoc_type_name: "Item".to_string(),
        };
        if let ResolvedType::QualifiedAssociatedType {
            generic_name,
            assoc_type_name,
        } = ty
        {
            assert_eq!(generic_name, "C");
            assert_eq!(assoc_type_name, "Item");
        } else {
            panic!("Expected QualifiedAssociatedType");
        }
    }

    #[test]
    fn test_resolved_type_serialization_roundtrip() {
        let types = vec![
            ResolvedType::Unit,
            ResolvedType::Never,
            ResolvedType::Unknown,
            ResolvedType::Primitive(PrimitiveType::Number),
            ResolvedType::Primitive(PrimitiveType::BigInt),
            ResolvedType::Tuple(vec![
                ResolvedType::Primitive(PrimitiveType::Bool),
                ResolvedType::Primitive(PrimitiveType::String),
            ]),
        ];

        for ty in types {
            let json = serde_json::to_string(&ty).unwrap();
            let deserialized: ResolvedType = serde_json::from_str(&json).unwrap();
            assert_eq!(ty, deserialized);
        }
    }

    // =========================================================================
    // NamedType tests
    // =========================================================================

    #[test]
    fn test_named_type_creation() {
        let named = NamedType {
            name: "User".to_string(),
            id: SymbolId(0),
            module: ModuleId(0),
        };
        assert_eq!(named.name, "User");
    }

    #[test]
    fn test_named_type_equality() {
        let a = NamedType {
            name: "User".to_string(),
            id: SymbolId(0),
            module: ModuleId(0),
        };
        let b = NamedType {
            name: "User".to_string(),
            id: SymbolId(0),
            module: ModuleId(0),
        };
        assert_eq!(a, b);
    }

    #[test]
    fn test_named_type_inequality_different_name() {
        let a = NamedType {
            name: "User".to_string(),
            id: SymbolId(0),
            module: ModuleId(0),
        };
        let b = NamedType {
            name: "Admin".to_string(),
            id: SymbolId(0),
            module: ModuleId(0),
        };
        assert_ne!(a, b);
    }

    // =========================================================================
    // GenericType tests
    // =========================================================================

    #[test]
    fn test_generic_type_single_param() {
        let generic_ty = GenericType {
            base: Box::new(NamedType {
                name: "Vec".to_string(),
                id: SymbolId(0),
                module: ModuleId(0),
            }),
            params: vec![GenericParam::Type(ResolvedType::Primitive(
                PrimitiveType::Number,
            ))],
        };
        assert_eq!(generic_ty.params.len(), 1);
    }

    #[test]
    fn test_generic_type_multiple_params() {
        let generic_ty = GenericType {
            base: Box::new(NamedType {
                name: "HashMap".to_string(),
                id: SymbolId(0),
                module: ModuleId(0),
            }),
            params: vec![
                GenericParam::Type(ResolvedType::Primitive(PrimitiveType::String)),
                GenericParam::Type(ResolvedType::Primitive(PrimitiveType::Number)),
            ],
        };
        assert_eq!(generic_ty.params.len(), 2);
    }

    // =========================================================================
    // GenericParam tests
    // =========================================================================

    #[test]
    fn test_generic_param_type() {
        let param = GenericParam::Type(ResolvedType::Primitive(PrimitiveType::Number));
        assert!(matches!(param, GenericParam::Type(_)));
    }

    #[test]
    fn test_generic_param_lifetime() {
        let param = GenericParam::Lifetime("'a".to_string());
        if let GenericParam::Lifetime(lt) = param {
            assert_eq!(lt, "'a");
        } else {
            panic!("Expected Lifetime");
        }
    }

    #[test]
    fn test_generic_param_const() {
        let param = GenericParam::Const(42);
        if let GenericParam::Const(val) = param {
            assert_eq!(val, 42);
        } else {
            panic!("Expected Const");
        }
    }

    // =========================================================================
    // FunctionType tests
    // =========================================================================

    #[test]
    fn test_function_type_no_params() {
        let func = FunctionType {
            param_names: vec![],
            param_types: vec![],
            return_type: Box::new(ResolvedType::Unit),
        };
        assert!(func.param_names.is_empty());
        assert!(func.param_types.is_empty());
    }

    #[test]
    fn test_function_type_with_params() {
        let func = FunctionType {
            param_names: vec!["a".to_string(), "b".to_string()],
            param_types: vec![
                ResolvedType::Primitive(PrimitiveType::Number),
                ResolvedType::Primitive(PrimitiveType::String),
            ],
            return_type: Box::new(ResolvedType::Primitive(PrimitiveType::Bool)),
        };
        assert_eq!(func.param_names.len(), 2);
        assert_eq!(func.param_types.len(), 2);
    }

    // =========================================================================
    // SymbolTable tests
    // =========================================================================

    #[test]
    fn test_symbol_table_new() {
        let table = SymbolTable::new();
        // No symbols initially
        assert_eq!(table.iter().count(), 0);
    }

    #[test]
    fn test_symbol_table_add_and_get() {
        let mut table = SymbolTable::new();
        let symbol = SymbolInfo::Variable {
            name: "x".to_string(),
            ty: ResolvedType::Primitive(PrimitiveType::Number),
        };
        let id = table.add(symbol);
        assert!(table.get(id).is_some());
    }

    #[test]
    fn test_symbol_table_increments_id() {
        let mut table = SymbolTable::new();
        let id1 = table.add(SymbolInfo::Variable {
            name: "x".to_string(),
            ty: ResolvedType::Unit,
        });
        let id2 = table.add(SymbolInfo::Variable {
            name: "y".to_string(),
            ty: ResolvedType::Unit,
        });
        assert_eq!(id1, SymbolId(0));
        assert_eq!(id2, SymbolId(1));
    }

    #[test]
    fn test_symbol_table_get_nonexistent() {
        let table = SymbolTable::new();
        assert!(table.get(SymbolId(999)).is_none());
    }

    #[test]
    fn test_symbol_table_get_mut() {
        let mut table = SymbolTable::new();
        let id = table.add(SymbolInfo::Variable {
            name: "x".to_string(),
            ty: ResolvedType::Unit,
        });
        // Can get mutable reference
        assert!(table.get_mut(id).is_some());
    }

    #[test]
    fn test_symbol_table_iter() {
        let mut table = SymbolTable::new();
        table.add(SymbolInfo::Variable {
            name: "x".to_string(),
            ty: ResolvedType::Unit,
        });
        table.add(SymbolInfo::Variable {
            name: "y".to_string(),
            ty: ResolvedType::Unit,
        });
        assert_eq!(table.iter().count(), 2);
    }

    // =========================================================================
    // SymbolInfo tests
    // =========================================================================

    #[test]
    fn test_symbol_info_name_variable() {
        let info = SymbolInfo::Variable {
            name: "x".to_string(),
            ty: ResolvedType::Unit,
        };
        assert_eq!(info.name(), Some("x"));
    }

    #[test]
    fn test_symbol_info_name_function() {
        let info = SymbolInfo::Function {
            name: "foo".to_string(),
            signature: FunctionType {
                param_names: vec![],
                param_types: vec![],
                return_type: Box::new(ResolvedType::Unit),
            },
            generics: vec![],
            owner_type: None,
            param_patterns: vec![],
            is_async: false,
        };
        assert_eq!(info.name(), Some("foo"));
    }

    #[test]
    fn test_symbol_info_name_struct() {
        let info = SymbolInfo::Struct {
            name: "MyStruct".to_string(),
            kind: StructKind::Plain,
            fields: vec![],
            generics: vec![],
            inherent_methods: HashMap::new(),
            implemented_traits: HashMap::new(),
        };
        assert_eq!(info.name(), Some("MyStruct"));
    }

    #[test]
    fn test_symbol_info_name_enum() {
        let info = SymbolInfo::Enum {
            name: "MyEnum".to_string(),
            variants: IndexMap::new(),
            generics: vec![],
            inherent_methods: HashMap::new(),
            implemented_traits: HashMap::new(),
        };
        assert_eq!(info.name(), Some("MyEnum"));
    }

    #[test]
    fn test_symbol_info_name_wasm_module_none() {
        let info = SymbolInfo::WasmBindgenModule {
            import_path: "./pkg/mod.js".to_string(),
            functions: IndexMap::new(),
        };
        assert_eq!(info.name(), None);
    }

    #[test]
    fn test_symbol_info_name_foreign_module_none() {
        let info = SymbolInfo::ForeignModule {
            abi: Some("C".to_string()),
            functions: IndexMap::new(),
        };
        assert_eq!(info.name(), None);
    }

    #[test]
    fn test_symbol_info_is_type_struct() {
        let info = SymbolInfo::Struct {
            name: "Test".to_string(),
            kind: StructKind::Plain,
            fields: vec![],
            generics: vec![],
            inherent_methods: HashMap::new(),
            implemented_traits: HashMap::new(),
        };
        assert!(info.is_type());
    }

    #[test]
    fn test_symbol_info_is_type_enum() {
        let info = SymbolInfo::Enum {
            name: "Test".to_string(),
            variants: IndexMap::new(),
            generics: vec![],
            inherent_methods: HashMap::new(),
            implemented_traits: HashMap::new(),
        };
        assert!(info.is_type());
    }

    #[test]
    fn test_symbol_info_is_type_trait() {
        let info = SymbolInfo::Trait {
            name: "Test".to_string(),
            generics: vec![],
            supertraits: vec![],
            associated_types: vec![],
            method_signatures: IndexMap::new(),
        };
        assert!(info.is_type());
    }

    #[test]
    fn test_symbol_info_is_type_function_false() {
        let info = SymbolInfo::Function {
            name: "foo".to_string(),
            signature: FunctionType {
                param_names: vec![],
                param_types: vec![],
                return_type: Box::new(ResolvedType::Unit),
            },
            generics: vec![],
            owner_type: None,
            param_patterns: vec![],
            is_async: false,
        };
        assert!(!info.is_type());
    }

    #[test]
    fn test_symbol_info_is_type_variable_false() {
        let info = SymbolInfo::Variable {
            name: "x".to_string(),
            ty: ResolvedType::Unit,
        };
        assert!(!info.is_type());
    }

    #[test]
    fn test_symbol_info_is_callable_function() {
        let info = SymbolInfo::Function {
            name: "foo".to_string(),
            signature: FunctionType {
                param_names: vec![],
                param_types: vec![],
                return_type: Box::new(ResolvedType::Unit),
            },
            generics: vec![],
            owner_type: None,
            param_patterns: vec![],
            is_async: false,
        };
        assert!(info.is_callable());
    }

    #[test]
    fn test_symbol_info_is_callable_variable_false() {
        let info = SymbolInfo::Variable {
            name: "x".to_string(),
            ty: ResolvedType::Unit,
        };
        assert!(!info.is_callable());
    }

    #[test]
    fn test_symbol_info_as_function_success() {
        let sig = FunctionType {
            param_names: vec!["a".to_string()],
            param_types: vec![ResolvedType::Primitive(PrimitiveType::Number)],
            return_type: Box::new(ResolvedType::Unit),
        };
        let info = SymbolInfo::Function {
            name: "foo".to_string(),
            signature: sig.clone(),
            generics: vec![],
            owner_type: None,
            param_patterns: vec![],
            is_async: false,
        };
        assert!(info.as_function().is_some());
        assert_eq!(info.as_function().unwrap().param_names, vec!["a"]);
    }

    #[test]
    fn test_symbol_info_as_function_non_function() {
        let info = SymbolInfo::Variable {
            name: "x".to_string(),
            ty: ResolvedType::Unit,
        };
        assert!(info.as_function().is_none());
    }

    #[test]
    fn test_symbol_info_get_inherent_method_struct() {
        let mut methods = HashMap::new();
        methods.insert("process".to_string(), SymbolId(42));

        let info = SymbolInfo::Struct {
            name: "Test".to_string(),
            kind: StructKind::Plain,
            fields: vec![],
            generics: vec![],
            inherent_methods: methods,
            implemented_traits: HashMap::new(),
        };

        assert_eq!(info.get_inherent_method("process"), Some(SymbolId(42)));
        assert_eq!(info.get_inherent_method("nonexistent"), None);
    }

    #[test]
    fn test_symbol_info_get_inherent_method_enum() {
        let mut methods = HashMap::new();
        methods.insert("variant_count".to_string(), SymbolId(99));

        let info = SymbolInfo::Enum {
            name: "Test".to_string(),
            variants: IndexMap::new(),
            generics: vec![],
            inherent_methods: methods,
            implemented_traits: HashMap::new(),
        };

        assert_eq!(
            info.get_inherent_method("variant_count"),
            Some(SymbolId(99))
        );
    }

    #[test]
    fn test_symbol_info_get_inherent_method_variable_none() {
        let info = SymbolInfo::Variable {
            name: "x".to_string(),
            ty: ResolvedType::Unit,
        };
        assert_eq!(info.get_inherent_method("anything"), None);
    }

    // =========================================================================
    // StructKind tests
    // =========================================================================

    #[test]
    fn test_struct_kind_default() {
        assert_eq!(StructKind::default(), StructKind::Plain);
    }

    #[test]
    fn test_struct_kind_equality() {
        assert_eq!(StructKind::Unit, StructKind::Unit);
        assert_eq!(StructKind::Tuple, StructKind::Tuple);
        assert_eq!(StructKind::Plain, StructKind::Plain);
        assert_ne!(StructKind::Unit, StructKind::Tuple);
    }

    // =========================================================================
    // EnumVariant tests
    // =========================================================================

    #[test]
    fn test_enum_variant_unit() {
        let variant = EnumVariant::Unit;
        assert!(matches!(variant, EnumVariant::Unit));
    }

    #[test]
    fn test_enum_variant_tuple() {
        let variant = EnumVariant::Tuple(vec![
            ResolvedType::Primitive(PrimitiveType::Number),
            ResolvedType::Primitive(PrimitiveType::String),
        ]);
        if let EnumVariant::Tuple(fields) = variant {
            assert_eq!(fields.len(), 2);
        } else {
            panic!("Expected Tuple");
        }
    }

    #[test]
    fn test_enum_variant_struct() {
        let variant = EnumVariant::Struct(vec![
            (
                "x".to_string(),
                ResolvedType::Primitive(PrimitiveType::Number),
            ),
            (
                "y".to_string(),
                ResolvedType::Primitive(PrimitiveType::Number),
            ),
        ]);
        if let EnumVariant::Struct(fields) = variant {
            assert_eq!(fields.len(), 2);
            assert_eq!(fields[0].0, "x");
        } else {
            panic!("Expected Struct");
        }
    }

    // =========================================================================
    // DereferenceSemantics tests
    // =========================================================================

    #[test]
    fn test_dereference_semantics() {
        assert_eq!(DereferenceSemantics::Copy, DereferenceSemantics::Copy);
        assert_eq!(DereferenceSemantics::Move, DereferenceSemantics::Move);
        assert_ne!(DereferenceSemantics::Copy, DereferenceSemantics::Move);
    }

    // =========================================================================
    // ImplInfo tests
    // =========================================================================

    #[test]
    fn test_impl_info_creation() {
        let impl_info = ImplInfo {
            trait_name: "Iterator".to_string(),
            generic_bindings: HashMap::new(),
            associated_types: HashMap::new(),
        };
        assert_eq!(impl_info.trait_name, "Iterator");
    }

    #[test]
    fn test_impl_info_with_associated_types() {
        let mut assoc_types = HashMap::new();
        assoc_types.insert(
            "Item".to_string(),
            ResolvedType::Primitive(PrimitiveType::Number),
        );

        let impl_info = ImplInfo {
            trait_name: "Iterator".to_string(),
            generic_bindings: HashMap::new(),
            associated_types: assoc_types,
        };

        assert!(impl_info.associated_types.contains_key("Item"));
    }

    // =========================================================================
    // ResolvedName tests
    // =========================================================================

    #[test]
    fn test_resolved_name_symbol() {
        let resolved = ResolvedName::Symbol(SymbolId(42));
        assert!(matches!(resolved, ResolvedName::Symbol(SymbolId(42))));
    }

    #[test]
    fn test_resolved_name_type() {
        let resolved = ResolvedName::Type(ResolvedType::Primitive(PrimitiveType::String));
        assert!(matches!(resolved, ResolvedName::Type(_)));
    }

    // =========================================================================
    // GenericParamDef tests
    // =========================================================================

    #[test]
    fn test_generic_param_def_no_bounds() {
        let def = GenericParamDef {
            name: "T".to_string(),
            bounds: vec![],
        };
        assert_eq!(def.name, "T");
        assert!(def.bounds.is_empty());
    }

    #[test]
    fn test_generic_param_def_with_bounds() {
        let def = GenericParamDef {
            name: "T".to_string(),
            bounds: vec![ResolvedType::Named(NamedType {
                name: "Clone".to_string(),
                id: SymbolId(0),
                module: ModuleId(0),
            })],
        };
        assert_eq!(def.bounds.len(), 1);
    }
}
