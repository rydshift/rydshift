//! Output names allocated for crate items, members, and fields.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::names::{NameScope, Positional, is_positional, is_reserved, value_case};
use super::runtime::javascript::AdtField;
use super::runtime::{RuntimeType, RuntimeValue};
use crate::ir::adt::AdtKind;
use crate::ir::generics::GenericParamId;
use crate::ir::item::{Function, FunctionKind, Item};
use crate::ir::references;
use crate::ir::std_item::StdType;
use crate::ir::symbol::{ModuleId, SymbolId};
use crate::ir::types::Type;
use crate::ir::{Crate, CrateKind};
use crate::translation::{Fieldless, Names};

/// How an item's Rust name becomes its output name.
enum NameCase {
    Kept,
    Value,
}

enum InherentMemberName {
    Constructor,
    Ordinary,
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

/// The member of a record that holds the record of an associated type's bound. The underscore
/// keeps it apart from a method: a method's name has none once it is in camel case.
/// The member of a trait's record that holds the drop glue of the associated type `name`.
pub(super) fn associated_drop_member(name: &str) -> String {
    format!("{name}_drop")
}

pub(super) fn associated_bound_member(names: Names, name: &str, bound_index: usize) -> String {
    format!("{}_{bound_index}", value_case(names, name))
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

    fn output(&self, names: Names, rust_name: &str) -> String {
        match (self, names) {
            (Self::Constructor, Names::Camel) => "make".to_string(),
            (Self::Constructor, Names::Preserve) | (Self::Ordinary, _) => {
                value_case(names, rust_name)
            }
        }
    }
}

pub(super) struct Naming {
    pub(super) symbols: HashMap<SymbolId, ItemName>,
    pub(super) fields: HashMap<(SymbolId, usize, usize), String>,
    pub(super) scopes: HashMap<ModuleId, NameScope>,
    pub(super) exports: BTreeSet<SymbolId>,
    /// The runtime exports a module binds under another name, because an item of its own has
    /// the export's name.
    pub(super) runtime_aliases: HashMap<(ModuleId, &'static str), String>,
    /// The name, or the member of its type's object, of the promise a JavaScript caller gets
    /// from a function that gives a future; the function itself is named for Rust's callers.
    pub(super) promised: HashMap<SymbolId, String>,
    /// The key each enum's values carry the name of their variant under, where it is not `tag`.
    tags: HashMap<SymbolId, String>,
}

pub(super) struct ItemName {
    pub(super) host: SymbolId,
    pub(super) binding: String,
    pub(super) member: Option<String>,
}

impl Naming {
    pub(super) fn of(krate: &Crate) -> Self {
        let mut naming = Naming {
            symbols: HashMap::new(),
            fields: HashMap::new(),
            scopes: HashMap::new(),
            exports: BTreeSet::new(),
            runtime_aliases: HashMap::new(),
            promised: HashMap::new(),
            tags: HashMap::new(),
        };
        let runtime = runtime_names();
        for module in krate.all_modules() {
            let scope = naming.scopes.entry(module.id).or_default();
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
                                let binding =
                                    scope.fresh(&value_case(krate.program.names, &symbol.name));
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
                            let binding =
                                scope.fresh(&value_case(krate.program.names, &symbol.name));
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
                                let binding =
                                    scope.fresh(&value_case(krate.program.names, &symbol.name));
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
                                let binding =
                                    scope.fresh(&value_case(krate.program.names, &symbol.name));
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
                        NameCase::Value => value_case(krate.program.names, &symbol.name),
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
                    if reachable {
                        naming.exports.insert(id);
                    }
                }
            }
            // The runtime's names are taken in every module, so nothing a function binds can
            // hide one. An item that already has one keeps it, and the export is renamed.
            for name in &runtime {
                if !scope.reserve(name) {
                    naming
                        .runtime_aliases
                        .insert((module.id, name), scope.fresh(&mirror_alias(name)));
                }
            }
        }
        naming.name_members(krate);
        naming.name_cross_module_exports(krate);
        naming
    }

    fn name_cross_module_exports(&mut self, krate: &Crate) {
        // What each module's generated code names. A method of a type's own impl is generated
        // beside the type, so what it names is named from the type's module, wherever the
        // impl is written.
        let mut referenced: BTreeMap<ModuleId, BTreeSet<SymbolId>> = BTreeMap::new();
        for module in krate.all_modules() {
            for item in &module.items {
                references::item_symbols(item, referenced.entry(module.id).or_default());
                let Item::Impl(implementation) = item else {
                    continue;
                };
                let host = match implementation.self_ty.peel_references() {
                    Type::Adt(host, _) if implementation.trait_ref.is_none() => {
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

    /// The key a value of the enum `symbol` carries the name of its variant under.
    pub(super) fn tag(&self, symbol: SymbolId) -> &str {
        self.tags
            .get(&symbol)
            .map_or(AdtField::Tag.as_str(), String::as_str)
    }

    fn name_members(&mut self, krate: &Crate) {
        let mut member_scopes: HashMap<SymbolId, NameScope> = HashMap::new();
        // The values of an enum written as an object are members of its type's object, which
        // no method may take.
        for adt in krate
            .all_modules()
            .flat_map(|module| &module.items)
            .filter_map(|item| match item {
                Item::Adt(adt) => Some(adt),
                Item::Function(_)
                | Item::Trait(_)
                | Item::TypeAlias(_)
                | Item::Constant(_)
                | Item::Impl(_) => None,
            })
        {
            let decided = krate.decisions.at(Some(adt.symbol));
            if let Some(tag) = decided.tag {
                self.tags.insert(adt.symbol, tag.0);
            }
            let fieldless = adt.fields().filter(|fields| fields.is_fieldless_enum());
            if decided.fieldless != Fieldless::Union
                && let Some(fields) = fieldless
            {
                let scope = member_scopes.entry(adt.symbol).or_default();
                for variant in &fields.variants {
                    scope.reserve(&variant.name);
                }
            }
        }
        for module in krate.all_modules() {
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
                                fields.reserve(self.tag(adt.symbol));
                            }
                            for (field_index, field) in variant.fields.iter().enumerate() {
                                let wanted = field.name.as_deref().map_or_else(
                                    || field_index.to_string(),
                                    |name| value_case(krate.program.names, name),
                                );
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
                        let Type::Adt(host_id, _) = implementation.self_ty.peel_references() else {
                            continue;
                        };
                        for function in &implementation.functions {
                            let (Some(host), Some(symbol)) = (
                                self.symbols.get(host_id),
                                krate.symbols.get(function.symbol),
                            ) else {
                                continue;
                            };
                            let wanted = InherentMemberName::parse(&symbol.name)
                                .output(krate.program.names, &symbol.name);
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
fn promises(function: &Function) -> bool {
    function.reachable && matches!(function.output, Type::Std(StdType::Future, _))
}
