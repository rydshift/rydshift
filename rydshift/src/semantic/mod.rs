//! # Semantic Analyzer Main Module (Exhaustive & Final)
//!
//! This module contains the core logic for the semantic analysis phase.
//! It defines the `SemanticAnalyzer` struct, which traverses the `syn` AST,
//! resolves symbols and types, and builds our high-level Intermediate Representation (IR).

// --- Module Structure ---
pub mod analyze;
pub mod blocks;
pub mod patterns;
pub mod statements;
pub mod types;

pub use blocks::*;
pub use patterns::*;
pub use statements::*;
pub use types::*;

// Re-export the derive macro for convenience
pub use rydshift_derive::SemanticInfo;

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

#[derive(Debug)]
pub struct SymbolTable<'id> {
    symbols: HashMap<SymbolId, SymbolInfo<'id>>,
    next_id: usize,
}

impl<'id> SymbolTable<'id> {
    fn new() -> Self {
        Self {
            symbols: HashMap::new(),
            next_id: 0,
        }
    }
    fn add(&mut self, symbol_info: SymbolInfo<'id>) -> SymbolId {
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

#[derive(Debug, Clone)]
pub struct Scope {
    parent: Option<Box<Scope>>,
    symbols: HashMap<String, SymbolId>,
    /// Tracks shadow counts for variable names to generate unique output names.
    /// Key is the original Rust name, value is the next shadow index to use.
    shadow_counts: HashMap<String, u32>,
}

impl Scope {
    fn new() -> Self {
        Self {
            parent: None,
            symbols: HashMap::new(),
            shadow_counts: HashMap::new(),
        }
    }
    fn new_child(&self) -> Scope {
        Self {
            parent: Some(Box::new(self.clone())),
            symbols: HashMap::new(),
            // Inherit shadow counts so nested scopes continue the numbering sequence
            shadow_counts: self.shadow_counts.clone(),
        }
    }
    /// Define a symbol in the current scope.
    /// If the name shadows a previous definition (in this scope or any parent),
    /// returns a renamed version (e.g., "x__1", "x__2").
    /// Otherwise returns the original name.
    fn define(&mut self, name: String, id: SymbolId) -> String {
        // Check if this name already exists in current scope or any parent scope
        let is_shadowing = self.symbols.contains_key(&name)
            || self
                .parent
                .as_ref()
                .map_or(false, |p| p.resolve(&name, &[]).is_some());

        let output_name = if is_shadowing {
            // Get or initialize the shadow count for this name
            let count = self.shadow_counts.entry(name.clone()).or_insert(0);
            *count += 1;
            // Use $N suffix - $ is valid in JS identifiers and won't be transformed by camelCase
            format!("{}${}", name, count)
        } else {
            name.clone()
        };

        // Map original name -> SymbolId (for resolution by original name)
        self.symbols.insert(name, id);

        output_name
    }
    fn resolve(
        &self,
        name: &str,
        generic_context: &[HashMap<String, SymbolId>],
    ) -> Option<SymbolId> {
        self.symbols.get(name).copied().or_else(|| {
            for generic_scope in generic_context.iter().rev() {
                if let Some(id) = generic_scope.get(name) {
                    return Some(*id);
                }
            }
            self.parent
                .as_ref()
                .and_then(|p| p.resolve(name, generic_context))
        })
    }
}

/// A generic parameter definition with its name and trait bounds.
#[derive(Debug, Clone)]
pub struct GenericParamDef<'id> {
    pub name: String,
    pub bounds: Vec<ResolvedType<'id>>,
}

pub struct Module<'id> {
    pub id: ModuleId<'id>,
    pub symbol_table: SymbolTable<'id>,
    pub items: Vec<ResolvedItem<'id>>,
}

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
    pub(super) module: &'a mut Module<'id>,
    pub(super) current_scope: Scope,
    pub(super) function_return_type_stack: Vec<ResolvedType<'id>>,
    pub(super) loop_break_type_stack: Vec<Option<ResolvedType<'id>>>,
    pub(super) loop_label_stack: Vec<Option<String>>,
    pub(super) async_context_stack: Vec<bool>,
    pub(super) unsafe_context_stack: Vec<bool>,
    pub(super) generic_context_stack: Vec<HashMap<String, SymbolId>>,
    /// The current Self type name when inside an impl block (e.g., "Calculator")
    pub(super) current_self_type_name: Option<String>,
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
pub fn analyze_file<'id>(file: &syn::File, guard: Guard<'id>) -> Result<Module<'id>, ()> {
    let module_id = ModuleId(guard.into());
    let mut module = Module {
        id: module_id,
        symbol_table: SymbolTable::new(),
        items: Vec::new(),
    };
    let mut analyzer = SemanticAnalyzer {
        module: &mut module,
        current_scope: Scope::new(),
        function_return_type_stack: Vec::new(),
        loop_break_type_stack: Vec::new(),
        loop_label_stack: Vec::new(),
        async_context_stack: vec![false], // Start in a non-async context
        unsafe_context_stack: vec![false], // Start in a safe context
        generic_context_stack: Vec::new(),
        current_self_type_name: None,
    };
    analyzer.visit_file(file);
    Ok(module)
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
