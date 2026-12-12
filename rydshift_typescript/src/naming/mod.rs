//! Output names allocated for crate items, members, and fields.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use rydshift_ir::adt::AdtKind;
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::host::web::workers::{WorkerEntry, WorkerFunction};
use rydshift_ir::item::{Function, FunctionKind, Item};
use rydshift_ir::references::{self, References};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{ModuleId, SymbolId};
use rydshift_ir::types::Type;
use rydshift_ir::{Crate, CrateKind, Module};

pub(crate) mod records;

use super::TsCodegen;
use super::names::{NameScope, Positional, is_positional, is_reserved, value_case};
use super::reexports::{ReexportName, reexported};
use super::runtime::RuntimeValue;
use super::runtime::javascript::AdtField;
use super::runtime::types::RuntimeType;
use records::RecordNames;

/// How an item's Rust name becomes its output name.
enum NameCase {
    Kept,
    Value,
}

enum InherentMemberName {
    Constructor,
    Ordinary,
}

/// Items a generated module beside its Rust module imports.
struct BesideExports<'a>(&'a mut BTreeSet<SymbolId>);

impl References for BesideExports<'_> {
    fn symbol(&mut self, _symbol: SymbolId) {}

    /// A function a worker can run, which the module written for its worker imports, what a
    /// closure or a generic instance it is written of names, and the records its messages'
    /// collections keep.
    fn reified(&mut self, operand: &Expression, pointer: &Type, worker: Option<&WorkerFunction>) {
        let Some(worker) = worker else {
            return;
        };
        references::coercions::worker_symbols(worker, self.0);
        match WorkerEntry::named(operand, pointer) {
            Some(symbol) => {
                self.0.insert(symbol);
            }
            None => references::expression_symbols(operand, self.0),
        }
    }
}

/// Every name the runtime exports.
fn runtime_names() -> BTreeSet<&'static str> {
    RuntimeValue::ALL
        .iter()
        .map(|value| value.as_str())
        .chain(RuntimeType::ALL.iter().map(|ty| ty.as_str()))
        .collect()
}

fn is_identifier(name: &str) -> bool {
    let mut characters = name.chars();
    characters
        .next()
        .is_some_and(|first| first.is_alphabetic() || first == '_')
        && characters.all(|character| character.is_alphanumeric() || character == '_')
}

/// A type parameter keeps the name Rust gives it. One Rust does not name (`impl Trait` in a
/// parameter), and one whose name the module binds for something else, is named by its
/// position, so a type the compiler writes out inside the item is never taken for it.
pub(super) fn generic_parameter(id: &GenericParamId, module: Option<&NameScope>) -> String {
    if is_identifier(&id.name)
        && !is_reserved(&id.name)
        && !is_positional(&id.name)
        && !module.is_some_and(|scope| scope.contains(&id.name))
    {
        id.name.clone()
    } else {
        Positional::Parameter.name(id.index)
    }
}

/// A const parameter is a value the function is handed under the name Rust gives it, with
/// underscores after it while the module binds that name for something else.
pub(super) fn const_parameter(id: &GenericParamId, module: Option<&NameScope>) -> String {
    let mut name = id.name.clone();
    while is_reserved(&name)
        || is_positional(&name)
        || module.is_some_and(|scope| scope.contains(&name))
    {
        name.push('_');
    }
    name
}

/// The member of a trait's record that holds the drop glue of the associated type `name`.
pub(super) fn associated_drop_member(name: &str) -> String {
    format!("{name}_drop")
}

/// The member of a record that holds the record of an associated type's bound. The underscore
/// keeps it apart from a method: a method's name has none once it is in camel case.
pub(super) fn associated_bound_member(name: &str, bound_index: usize) -> String {
    format!("{}_{bound_index}", value_case(name))
}

/// The name a module binds a runtime export under when an item of its own has that name.
fn mirror_alias(name: &str) -> String {
    let mut characters = name.chars();
    match characters.next() {
        Some(first) if first.is_lowercase() => {
            format!("mirror{}{}", first.to_uppercase(), characters.as_str())
        }
        Some(_) | None => format!("Mirror{name}"),
    }
}

impl InherentMemberName {
    fn parse(name: &str) -> Self {
        match name {
            "new" => Self::Constructor,
            _ => Self::Ordinary,
        }
    }

    fn output(&self, rust_name: &str) -> String {
        match self {
            Self::Constructor => "make".to_string(),
            Self::Ordinary => value_case(rust_name),
        }
    }
}

pub(super) struct Naming {
    pub(super) symbols: HashMap<SymbolId, ItemName>,
    pub(super) fields: HashMap<(SymbolId, usize, usize), String>,
    pub(super) scopes: HashMap<ModuleId, Rc<NameScope>>,
    pub(super) exports: BTreeSet<SymbolId>,
    /// The runtime exports a module binds under another name, because an item of its own has
    /// the export's name.
    pub(super) runtime_aliases: HashMap<(ModuleId, &'static str), String>,
    /// The name, or the member of its type's object, of the promise a JavaScript caller gets
    /// from a function that gives a future; the function itself is named for Rust's callers.
    pub(super) promised: HashMap<SymbolId, String>,
    /// The names of each trait's record types, which its module declares and exports with it.
    pub(super) records: HashMap<SymbolId, RecordNames>,
    /// The name of the interface of the associated types each trait impl gives, which its module
    /// declares and exports where the trait's records name the associated types of nested ones.
    pub(super) impl_types: HashMap<SymbolId, String>,
    /// What each module names the items it re-exports, in their order: none where the crates
    /// hold no such item.
    pub(super) reexports: HashMap<ModuleId, Vec<Option<ReexportName>>>,
}

pub(super) struct ItemName {
    pub(super) host: SymbolId,
    pub(super) binding: String,
    pub(super) member: Option<String>,
}

impl Naming {
    /// The names of the items of `krate` and of the crates it links, whose modules are `modules`.
    pub(super) fn of(krate: &Crate, modules: &[&Module]) -> Self {
        let mut naming = Naming {
            symbols: HashMap::new(),
            fields: HashMap::new(),
            scopes: HashMap::new(),
            exports: BTreeSet::new(),
            runtime_aliases: HashMap::new(),
            promised: HashMap::new(),
            records: HashMap::new(),
            impl_types: HashMap::new(),
            reexports: HashMap::new(),
        };
        let runtime = runtime_names();
        let reexported = reexported(modules);
        for module in modules.iter().copied() {
            let mut scope = NameScope::default();
            let scope = &mut scope;
            for item in &module.items {
                // A type, a trait and a constant, a generic one too, keep the name Rust gives
                // them; a function takes the case of a value.
                let (id, reachable, case) = match item {
                    Item::Adt(adt) => (Some(adt.symbol), adt.reachable, NameCase::Kept),
                    Item::TypeAlias(alias) => (Some(alias.symbol), alias.reachable, NameCase::Kept),
                    Item::Constant(constant) => {
                        (Some(constant.symbol), constant.reachable, NameCase::Kept)
                    }
                    Item::Function(function) => {
                        let case = match function.kind {
                            FunctionKind::Function => NameCase::Value,
                            FunctionKind::Constant => NameCase::Kept,
                        };
                        (Some(function.symbol), function.reachable, case)
                    }
                    Item::Trait(trait_item) => {
                        for function in trait_item
                            .methods
                            .iter()
                            .filter_map(|method| method.default.as_ref())
                        {
                            if let Some(symbol) = krate.symbols.get(function.symbol) {
                                let binding = scope.fresh(&value_case(&symbol.name));
                                naming.symbols.insert(
                                    function.symbol,
                                    ItemName {
                                        host: function.symbol,
                                        binding,
                                        member: None,
                                    },
                                );
                                naming.exports.insert(function.symbol);
                            }
                        }
                        (
                            Some(trait_item.symbol),
                            trait_item.reachable,
                            NameCase::Kept,
                        )
                    }
                    Item::Impl(implementation) => {
                        if let Some(symbol) = krate.symbols.get(implementation.symbol) {
                            let binding = scope.fresh(&value_case(&symbol.name));
                            naming.symbols.insert(
                                implementation.symbol,
                                ItemName {
                                    host: implementation.symbol,
                                    binding,
                                    member: None,
                                },
                            );
                            // A binary of the package may select any impl of its library.
                            if matches!(krate.kind, CrateKind::Library) {
                                naming.exports.insert(implementation.symbol);
                            }
                        }
                        let on_its_type = implementation.on_its_type();
                        for function in &implementation.functions {
                            if !on_its_type && let Some(symbol) = krate.symbols.get(function.symbol)
                            {
                                let binding = scope.fresh(&value_case(&symbol.name));
                                naming.symbols.insert(
                                    function.symbol,
                                    ItemName {
                                        host: function.symbol,
                                        binding,
                                        member: None,
                                    },
                                );
                                naming.exports.insert(function.symbol);
                            }
                        }
                        for constant in &implementation.associated_constants {
                            if let Some(symbol) = krate.symbols.get(constant.symbol) {
                                let binding = scope.fresh(&value_case(&symbol.name));
                                naming.symbols.insert(
                                    constant.symbol,
                                    ItemName {
                                        host: constant.symbol,
                                        binding,
                                        member: None,
                                    },
                                );
                                naming.exports.insert(constant.symbol);
                            }
                        }
                        (None, false, NameCase::Value)
                    }
                };
                if let Some(id) = id
                    && let Some(symbol) = krate.symbols.get(id)
                {
                    let wanted = match case {
                        NameCase::Kept => symbol.name.clone(),
                        NameCase::Value => value_case(&symbol.name),
                    };
                    // A JavaScript caller gets a promise under the function's own name.
                    let binding = if matches!(item, Item::Function(function) if promises(function))
                    {
                        naming.promised.insert(id, scope.fresh(&wanted));
                        scope.fresh(&format!("{wanted}Future"))
                    } else {
                        scope.fresh(&wanted)
                    };
                    naming.symbols.insert(
                        id,
                        ItemName {
                            host: id,
                            binding,
                            member: None,
                        },
                    );
                    // The crates that link a library name its private items too, as the glue
                    // that drops a public type names the private types it holds.
                    if reachable || matches!(krate.kind, CrateKind::Library) {
                        naming.exports.insert(id);
                    }
                }
            }
            // A name another file imports is not a name of this one's code, so what the module
            // re-exports may have one the runtime has.
            let mut exported = scope.clone();
            // The runtime's names are taken in every module, so nothing a function binds can
            // hide one. An item that already has one keeps it, and the export is renamed.
            for name in &runtime {
                if !scope.reserve(name) {
                    naming
                        .runtime_aliases
                        .insert((module.id, name), scope.fresh(&mirror_alias(name)));
                }
            }
            // A trait's record types take their names last, so that no item gives up its own.
            for item in &module.items {
                if let Item::Trait(trait_item) = item
                    && let Some(symbol) = krate.symbols.get(trait_item.symbol)
                {
                    let records = RecordNames::fresh(scope, &symbol.name);
                    records.reserve(&mut exported);
                    naming.records.insert(trait_item.symbol, records);
                }
            }
            for item in &module.items {
                if let Item::Impl(implementation) = item
                    && implementation.trait_ref.is_some()
                    && let Some(binding) = naming
                        .symbols
                        .get(&implementation.symbol)
                        .map(|name| format!("{}Types", name.binding))
                {
                    let types = scope.fresh(&binding);
                    exported.reserve(&types);
                    naming.impl_types.insert(implementation.symbol, types);
                }
            }
            if module.id.krate == krate.key && !module.reexports.items().is_empty() {
                naming.reexports.insert(
                    module.id,
                    ReexportName::of_module(&mut exported, module, &reexported),
                );
            }
            naming
                .scopes
                .insert(module.id, Rc::new(std::mem::take(scope)));
        }
        naming.name_members(krate, modules);
        naming.name_cross_module_exports(krate, modules);
        naming.name_beside_exports(modules);
        naming
    }

    fn name_beside_exports(&mut self, modules: &[&Module]) {
        let mut exports = BesideExports(&mut self.exports);
        for item in modules.iter().flat_map(|module| module.items.iter()) {
            references::item_symbols(item, &mut exports);
        }
    }

    fn name_cross_module_exports(&mut self, krate: &Crate, modules: &[&Module]) {
        // What each module's generated code names. A method of a type's own impl is generated
        // beside the type, so what it names is named from the type's module, wherever the
        // impl is written.
        let mut referenced: BTreeMap<ModuleId, BTreeSet<SymbolId>> = BTreeMap::new();
        for module in modules.iter().copied() {
            for item in &module.items {
                references::item_symbols(item, referenced.entry(module.id).or_default());
                let Item::Impl(implementation) = item else {
                    continue;
                };
                let host = match implementation.self_ty.peel_references() {
                    Type::Adt(host, _, _) if implementation.trait_ref.is_none() => {
                        krate.symbols.get(*host)
                    }
                    _ => None,
                };
                if let Some(host) = host.filter(|host| host.module != module.id) {
                    for function in &implementation.functions {
                        references::function_symbols(
                            function,
                            referenced.entry(host.module).or_default(),
                        );
                    }
                }
            }
        }
        for (module, symbols) in referenced {
            for symbol in symbols {
                let (Some(definition), Some(name)) =
                    (krate.symbols.get(symbol), self.symbols.get(&symbol))
                else {
                    continue;
                };
                if definition.module != module {
                    self.exports.insert(name.host);
                }
            }
        }
    }

    fn name_members(&mut self, krate: &Crate, modules: &[&Module]) {
        let mut member_scopes: HashMap<SymbolId, NameScope> = HashMap::new();
        for module in modules.iter().copied() {
            for item in &module.items {
                match item {
                    Item::Adt(adt) => {
                        let is_enum = adt
                            .fields()
                            .is_some_and(|fields| fields.kind == AdtKind::Enum);
                        let variants = adt.fields().into_iter().flat_map(|fields| &fields.variants);
                        for (variant_index, variant) in variants.enumerate() {
                            let mut fields = NameScope::default();
                            // A value of an enum carries the name of its variant under this key.
                            if is_enum {
                                fields.reserve(AdtField::Tag.as_str());
                            }
                            for (field_index, field) in variant.fields.iter().enumerate() {
                                let wanted = field
                                    .name
                                    .as_deref()
                                    .map_or_else(|| field_index.to_string(), value_case);
                                self.fields.insert(
                                    (adt.symbol, variant_index, field_index),
                                    fields.fresh(&wanted),
                                );
                            }
                        }
                    }
                    Item::Impl(implementation) => {
                        if implementation.trait_ref.is_some() {
                            continue;
                        }
                        let Type::Adt(host_id, _, _) = implementation.self_ty.peel_references()
                        else {
                            continue;
                        };
                        for function in &implementation.functions {
                            let (Some(host), Some(symbol)) = (
                                self.symbols.get(host_id),
                                krate.symbols.get(function.symbol),
                            ) else {
                                continue;
                            };
                            let wanted =
                                InherentMemberName::parse(&symbol.name).output(&symbol.name);
                            let scope = member_scopes.entry(*host_id).or_default();
                            let member = if promises(function) {
                                self.promised.insert(function.symbol, scope.fresh(&wanted));
                                scope.fresh(&format!("{wanted}Future"))
                            } else {
                                scope.fresh(&wanted)
                            };
                            self.symbols.insert(
                                function.symbol,
                                ItemName {
                                    host: *host_id,
                                    binding: host.binding.clone(),
                                    member: Some(member),
                                },
                            );
                        }
                    }
                    Item::Function(_) | Item::Trait(_) | Item::TypeAlias(_) | Item::Constant(_) => {
                    }
                }
            }
        }
    }
}

/// Whether a JavaScript caller of `function` gets a promise: it is reachable from outside its
/// crate and gives a future of the runtime's.
pub(super) fn promises(function: &Function) -> bool {
    function.reachable && matches!(function.output, Type::Std(StdType::Future, _))
}

impl TsCodegen<'_, '_> {
    /// The name of the type parameter `id` in the module being written.
    pub(crate) fn generic_parameter(&self, id: &GenericParamId) -> String {
        if let Some(name) = self.renamed_parameters.borrow().get(id) {
            return name.clone();
        }
        generic_parameter(id, self.naming.scopes.get(&self.module.id).map(Rc::as_ref))
    }

    /// The name of the const parameter `id` in the module being written.
    pub(crate) fn const_parameter(&self, id: &GenericParamId) -> String {
        const_parameter(id, self.naming.scopes.get(&self.module.id).map(Rc::as_ref))
    }
}
