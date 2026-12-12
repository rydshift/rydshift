//! What a crate's items are, by their ids: what code that names one needs of it.

mod contents;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use rustc_hash::{FxHashMap, FxHashSet};
use rydshift_ir::adt::Adt;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::item::{Function, Impl, Item, Trait, TraitMethod};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::{CrateKey, ModuleId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};
use rydshift_ir::{Crate, Module};

use crate::items::projected::instantiates;
use crate::paths;
use crate::reexports::{declared_names, reexport_names};
use contents::Contents;

/// What a function is a member of in Swift.
#[derive(Clone, Copy)]
pub(crate) enum Owner<'ir> {
    /// Its module's namespace.
    Module,
    /// The type an impl of no trait is of: a static member of the type.
    Inherent(&'ir Impl),
    /// The witness of the trait impl it is in.
    TraitImpl(&'ir Impl),
    /// The extension of the protocol of the trait it is a default method of.
    Trait(&'ir Trait),
}

pub(crate) struct CrateIndex<'ir> {
    own: CrateKey,
    modules: FxHashMap<ModuleId, &'ir Module>,
    /// The Swift module of the crate and of each it links, by its key.
    crates: FxHashMap<CrateKey, String>,
    /// The Swift modules of other crates a path has named since the module being generated began,
    /// which its file imports.
    named: RefCell<BTreeSet<String>>,
    adts: BTreeMap<SymbolId, &'ir Adt>,
    owners: FxHashMap<SymbolId, Owner<'ir>>,
    functions: FxHashMap<SymbolId, &'ir Function>,
    impls: BTreeMap<SymbolId, &'ir Impl>,
    impls_by_trait: FxHashMap<TraitId, Vec<&'ir Impl>>,
    implemented_adts: FxHashSet<(SymbolId, TraitId)>,
    /// Each method a trait of the crate declares, by its symbol.
    trait_methods: FxHashMap<SymbolId, &'ir TraitMethod>,
    traits: BTreeMap<SymbolId, &'ir Trait>,
    contents: Contents,
    /// The name of each item of a module whose name an earlier item of the same module already
    /// has: two declared in the bodies of different functions are one namespace's in Swift.
    renamed: FxHashMap<SymbolId, String>,
    /// The name each module of the crate gives each item it re-exports, in their order.
    reexports: FxHashMap<ModuleId, Vec<String>>,
    /// The names the crate's modules declare, which hide a Swift module of the same name.
    declared: FxHashSet<String>,
}

/// The names of the items of `module`, one of its crate's `modules`, that take another than their
/// own, each the first numbered form of its name no item of the module has. An impl's namespace yields to an item named as
/// the program wrote it, and every item to a module inside this one: Rust names a function and
/// a module apart, and Swift declares both in the one namespace.
fn renamed_items(krate: &Crate, inner: &[&str], module: &Module) -> Vec<(SymbolId, String)> {
    let (impls, written): (Vec<&Item>, Vec<&Item>) = module
        .items
        .iter()
        .partition(|item| matches!(item, Item::Impl(_)));
    let named: Vec<(SymbolId, &str)> = written
        .into_iter()
        .chain(impls)
        .filter_map(|item| {
            let symbol = item.symbol();
            Some((symbol, krate.symbols.get(symbol)?.name.as_str()))
        })
        .collect();
    let mut taken: FxHashSet<String> = inner.iter().map(|name| (*name).to_owned()).collect();
    let declared: FxHashSet<&str> = named
        .iter()
        .map(|(_, name)| *name)
        .chain(inner.iter().copied())
        .collect();
    let mut renamed = Vec::new();
    for (symbol, name) in named {
        if taken.insert(name.to_owned()) {
            continue;
        }
        let unused = (2_u32..)
            .map(|number| format!("{name}{number}"))
            .find(|candidate| !declared.contains(candidate.as_str()) && !taken.contains(candidate));
        if let Some(unused) = unused {
            taken.insert(unused.clone());
            renamed.push((symbol, unused));
        }
    }
    renamed
}

/// The members of const-specialized inherent impls. Swift erases a type's const arguments, so
/// these take private unique names and each resolved Rust call names its selected impl's member.
fn renamed_const_specialized_members(
    krate: &Crate,
    adts: &BTreeMap<SymbolId, &Adt>,
    inherent_impls: &[&Impl],
) -> Vec<(SymbolId, String)> {
    let mut occupied: FxHashSet<String> = inherent_impls
        .iter()
        .flat_map(|implementation| {
            implementation
                .functions
                .iter()
                .map(|function| function.symbol)
                .chain(
                    implementation
                        .associated_constants
                        .iter()
                        .map(|constant| constant.symbol),
                )
        })
        .filter_map(|symbol| krate.symbols.get(symbol).map(|named| named.name.clone()))
        .collect();
    let mut renamed = Vec::new();
    for implementation in inherent_impls {
        let Type::Adt(symbol, _, _) = &implementation.self_ty else {
            continue;
        };
        let Some(adt) = adts.get(symbol) else {
            continue;
        };
        let const_count = |generics: &rydshift_ir::generics::Generics| {
            generics
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
                .count()
        };
        if const_count(&implementation.generics) == const_count(&adt.generics) {
            continue;
        }
        for member in implementation
            .functions
            .iter()
            .map(|function| function.symbol)
            .chain(
                implementation
                    .associated_constants
                    .iter()
                    .map(|constant| constant.symbol),
            )
        {
            let Some(written) = krate.symbols.get(member).map(|symbol| symbol.name.as_str()) else {
                continue;
            };
            let mut candidate = format!("_{written}_ConstImpl{}", implementation.symbol.index);
            while !occupied.insert(candidate.clone()) {
                candidate.push('_');
            }
            renamed.push((member, candidate));
        }
    }
    renamed
}

impl<'ir> CrateIndex<'ir> {
    pub(crate) fn of(krate: &'ir Crate) -> Result<Self, String> {
        let mut adts = BTreeMap::new();
        let mut owners = FxHashMap::default();
        let mut functions = FxHashMap::default();
        let mut impls = BTreeMap::new();
        let mut impls_by_trait: FxHashMap<TraitId, Vec<&'ir Impl>> = FxHashMap::default();
        let mut implemented_adts: FxHashSet<(SymbolId, TraitId)> = FxHashSet::default();
        let mut inherent_impls: Vec<&'ir Impl> = Vec::new();
        let mut trait_methods = FxHashMap::default();
        let mut traits = BTreeMap::new();
        let mut modules = FxHashMap::default();
        let crate_modules: Vec<&'ir [Module]> = std::iter::once(Ok(krate.modules.as_slice()))
            .chain(krate.linked.iter().map(|linked| linked.items.load()))
            .collect::<Result<Vec<_>, String>>()?;
        for slice in &crate_modules {
            for module in *slice {
                modules.insert(module.id, module);
                for item in &module.items {
                    match item {
                        Item::Adt(adt) => {
                            adts.insert(adt.symbol, adt);
                        }
                        Item::Function(function) => {
                            owners.insert(function.symbol, Owner::Module);
                            functions.insert(function.symbol, function);
                        }
                        Item::Impl(implementation) => {
                            impls.insert(implementation.symbol, implementation);
                            let owner = match &implementation.trait_ref {
                                Some(trait_ref) => {
                                    impls_by_trait
                                        .entry(trait_ref.trait_id)
                                        .or_default()
                                        .push(implementation);
                                    if let Type::Adt(symbol, _, _) = implementation.self_ty {
                                        implemented_adts.insert((symbol, trait_ref.trait_id));
                                    }
                                    Owner::TraitImpl(implementation)
                                }
                                None => {
                                    inherent_impls.push(implementation);
                                    Owner::Inherent(implementation)
                                }
                            };
                            for function in &implementation.functions {
                                owners.insert(function.symbol, owner);
                                functions.insert(function.symbol, function);
                            }
                            for constant in &implementation.associated_constants {
                                owners.insert(constant.symbol, owner);
                            }
                        }
                        Item::Trait(trait_item) => {
                            traits.insert(trait_item.symbol, trait_item);
                            for method in &trait_item.methods {
                                trait_methods.insert(method.symbol, method);
                            }
                            for default in trait_item
                                .methods
                                .iter()
                                .filter_map(|method| method.default.as_ref())
                            {
                                owners.insert(default.symbol, Owner::Trait(trait_item));
                                functions.insert(default.symbol, default);
                            }
                        }
                        Item::TypeAlias(_) | Item::Constant(_) => {}
                    }
                }
            }
        }
        let mut renamed: FxHashMap<SymbolId, String> = FxHashMap::default();
        for slice in &crate_modules {
            let mut children: FxHashMap<&[String], Vec<&str>> = FxHashMap::default();
            for other in *slice {
                if let Some((last, parent)) = other.path.split_last() {
                    children.entry(parent).or_default().push(last.as_str());
                }
            }
            for module in *slice {
                let inner = children
                    .get(module.path.as_slice())
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                renamed.extend(renamed_items(krate, inner, module));
            }
        }
        renamed.extend(renamed_const_specialized_members(
            krate,
            &adts,
            &inherent_impls,
        ));
        Ok(CrateIndex {
            own: krate.key,
            modules,
            crates: std::iter::once((krate.key, &krate.name, &krate.origin))
                .chain(
                    krate
                        .linked
                        .iter()
                        .map(|linked| (linked.key, &linked.name, &linked.origin)),
                )
                .map(|(key, name, origin)| Ok((key, paths::swift_module(name, origin)?)))
                .collect::<Result<_, String>>()?,
            named: RefCell::new(BTreeSet::new()),
            reexports: reexport_names(krate, |symbol| match renamed.get(&symbol) {
                Some(renamed) => Some(renamed.clone()),
                None => Some(krate.symbols.get(symbol)?.name.clone()),
            }),
            declared: declared_names(krate),
            renamed,
            contents: contents::contents(krate, &traits),
            adts,
            owners,
            functions,
            impls,
            impls_by_trait,
            implemented_adts,
            trait_methods,
            traits,
        })
    }

    /// The Swift modules of other crates named since the last time this was asked.
    pub(crate) fn take_named(&self) -> BTreeSet<String> {
        self.named.take()
    }

    pub(crate) fn adt(&self, symbol: SymbolId) -> Option<&'ir Adt> {
        self.adts.get(&symbol).copied()
    }

    /// Each struct and enum of the crate's.
    pub(crate) fn adts(&self) -> impl Iterator<Item = &'ir Adt> + '_ {
        self.adts.values().copied()
    }

    /// The Swift path of the namespace of the module `symbol` is declared in, from the module
    /// `krate` is generated in: for another crate's, that crate's Swift module first.
    fn namespace(&self, krate: &Crate, symbol: SymbolId) -> Option<Vec<String>> {
        let declared = krate.symbols.get(symbol)?;
        let module = self.modules.get(&declared.module)?;
        let mut path = Vec::new();
        if symbol.krate != self.own {
            let module = self.crates.get(&symbol.krate)?;
            self.named.borrow_mut().insert(module.clone());
            path.push(module.clone());
        }
        path.extend(paths::namespace(module));
        // What the crate declares under a Swift module's name hides the module but where `::`
        // says it is one.
        if symbol.krate != self.own
            && path
                .first()
                .is_some_and(|name| self.declared.contains(name))
        {
            let within = path.split_off(1);
            let qualified = format!("{}::{}", path.concat(), paths::ROOT);
            return Some(
                std::iter::once(qualified)
                    .chain(within.into_iter().skip(1))
                    .collect(),
            );
        }
        Some(path)
    }

    /// The Swift path of the namespace of `module`, one of the crate's own.
    pub(crate) fn module_namespace(&self, module: ModuleId) -> Option<Vec<String>> {
        self.modules
            .get(&module)
            .map(|module| paths::namespace(module))
    }

    /// The name `module` gives each item it re-exports, in their order.
    pub(crate) fn reexport_names(&self, module: ModuleId) -> &[String] {
        self.reexports.get(&module).map_or(&[], Vec::as_slice)
    }

    /// The item of a module that is `symbol`, of any crate.
    pub(crate) fn item(&self, krate: &Crate, symbol: SymbolId) -> Option<&'ir Item> {
        let declared = krate.symbols.get(symbol)?;
        let module = self.modules.get(&declared.module).copied()?;
        module.items.iter().find(|item| item.symbol() == symbol)
    }

    /// The Swift path of the item `symbol` names: a type, a function, or a method of an impl.
    /// The Swift name of `symbol`: its Rust name, or the one it takes where an earlier item of its
    /// module has that.
    pub(crate) fn item_name(&self, krate: &Crate, symbol: SymbolId) -> Option<String> {
        match self.renamed.get(&symbol) {
            Some(renamed) => Some(renamed.clone()),
            None => Some(krate.symbols.get(symbol)?.name.clone()),
        }
    }

    /// The path of an item of a module from the Swift module of the crate that declares it, the
    /// same in every crate that names it.
    pub(crate) fn declared_path(&self, krate: &Crate, symbol: SymbolId) -> Option<Vec<String>> {
        let declared = krate.symbols.get(symbol)?;
        let module = self.modules.get(&declared.module)?;
        let mut path = vec![self.crates.get(&symbol.krate)?.clone()];
        path.extend(paths::namespace(module).into_iter().skip(1));
        path.push(self.item_name(krate, symbol)?);
        Some(path)
    }

    pub(crate) fn path(&self, krate: &Crate, symbol: SymbolId) -> Option<Vec<String>> {
        let name = self.item_name(krate, symbol)?;
        let mut path = match self.owners.get(&symbol) {
            // An impl of a type of the platform's is a namespace of its own, as a witness is.
            Some(Owner::Inherent(implementation))
                if matches!(implementation.self_ty.peel_references(), Type::Host(_)) =>
            {
                self.witness(krate, implementation.symbol)?
            }
            Some(Owner::Inherent(implementation)) => {
                self.type_path(krate, &implementation.self_ty)?
            }
            Some(Owner::TraitImpl(implementation)) => self.witness(krate, implementation.symbol)?,
            Some(Owner::Trait(trait_item)) => self.path(krate, trait_item.symbol)?,
            Some(Owner::Module) | None => self.namespace(krate, symbol)?,
        };
        path.push(name);
        Some(path)
    }

    /// The Swift path of the type a type of the crate's is, without its arguments.
    pub(crate) fn type_path(&self, krate: &Crate, ty: &Type) -> Option<Vec<String>> {
        let Type::Adt(symbol, _, _) = ty.peel_references() else {
            return None;
        };
        let mut path = self.namespace(krate, *symbol)?;
        path.push(self.item_name(krate, *symbol)?);
        Some(path)
    }

    /// The Swift path of the namespace of the trait impl `implementation`.
    pub(crate) fn witness(&self, krate: &Crate, implementation: SymbolId) -> Option<Vec<String>> {
        let mut path = self.namespace(krate, implementation)?;
        path.push(self.item_name(krate, implementation)?);
        Some(path)
    }

    /// Whether the crate has an impl of `trait_id` for the type `adt`, at any arguments.
    pub(crate) fn implements(&self, adt: SymbolId, trait_id: TraitId) -> bool {
        self.implemented_adts.contains(&(adt, trait_id))
    }

    /// The crate's impl of `trait_id` for exactly `ty`.
    pub(crate) fn impl_of(&self, trait_id: TraitId, ty: &Type) -> Option<&'ir Impl> {
        self.impls_by_trait
            .get(&trait_id)?
            .iter()
            .copied()
            .find(|implementation| implementation.self_ty == *ty)
    }

    /// The proof that `ty` implements `trait_id`, which stands for a protocol a type conforms to
    /// itself, among those the crate's calls and impls hand on.
    pub(crate) fn content(&self, trait_id: SymbolId, ty: &Type) -> Option<&Proof> {
        self.contents.get(&(trait_id, ty.clone()))
    }

    /// Each impl of the crate's or of a crate it links.
    pub(crate) fn impls(&self) -> impl Iterator<Item = &'ir Impl> + '_ {
        self.impls.values().copied()
    }

    /// The impls of `trait_id` of the crate and the crates it links.
    pub(crate) fn impls_of(&self, trait_id: TraitId) -> impl Iterator<Item = &'ir Impl> + '_ {
        self.impls_by_trait
            .get(&trait_id)
            .map(Vec::as_slice)
            .unwrap_or(&[])
            .iter()
            .copied()
    }

    /// What the crate's impl of `Iterator` for `ty` gives: its `Item`, at the arguments `ty`
    /// puts in the impl's type parameters where the impl is generic.
    pub(crate) fn iterator_item(&self, ty: &Type) -> Option<Type> {
        self.impls_of(TraitId::Std(StdTrait::Iterator))
            .find_map(|implementation| {
                let wanted: Vec<Type> = implementation
                    .generics
                    .params
                    .iter()
                    .map(|param| Type::Parameter(param.id.clone()))
                    .collect();
                let mut found = vec![None; wanted.len()];
                if !instantiates(&implementation.self_ty, ty, &wanted, &mut found) {
                    return None;
                }
                let item = implementation.associated_types.iter().find(|associated| {
                    associated.id == AssociatedTypeId::Std(StdAssociatedType::Item)
                })?;
                Some(item.ty.with_parameters(&|parameter| {
                    wanted
                        .iter()
                        .position(|wanted| *wanted == Type::Parameter(parameter.clone()))
                        .and_then(|position| found.get(position).cloned().flatten())
                }))
            })
    }

    pub(crate) fn implementation(&self, symbol: SymbolId) -> Option<&'ir Impl> {
        self.impls.get(&symbol).copied()
    }

    /// Each trait of the crate's or of a crate it links.
    pub(crate) fn traits(&self) -> impl Iterator<Item = &'ir Trait> + '_ {
        self.traits.values().copied()
    }

    /// The trait `symbol` names, of the crate or a crate it links.
    pub(crate) fn trait_item(&self, symbol: SymbolId) -> Option<&'ir Trait> {
        self.traits.get(&symbol).copied()
    }

    /// The method of a trait of the crate's `symbol` names, as the trait declares it.
    pub(crate) fn trait_method(&self, symbol: SymbolId) -> Option<&'ir TraitMethod> {
        self.trait_methods.get(&symbol).copied()
    }

    /// The function `symbol` names, with what it is a member of.
    pub(crate) fn function(&self, symbol: SymbolId) -> Option<(Owner<'ir>, &'ir Function)> {
        Some((*self.owners.get(&symbol)?, *self.functions.get(&symbol)?))
    }
}
