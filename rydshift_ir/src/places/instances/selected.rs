//! The types the crate instances the type parameters of its trait impls at, those the proofs that
//! select each impl name, and of its traits at, those its impls of each name, where no other crate
//! reaches the impl or the trait. A linked crate's impl or trait whose parameters it reads the
//! places of is reached by this crate's references only through this crate's proofs of it, and is
//! instanced at what those name.

use std::collections::{HashMap, HashSet};

use crate::Crate;
use crate::call::{Proof, TraitId};
use crate::generics::{GenericParamId, ParamOwner};
use crate::item::Item;
use crate::references::{References, item_symbols};
use crate::symbol::SymbolId;
use crate::types::Type;

use super::type_parameters;

/// The items of the crates a crate links that declare the type parameters the program reads the
/// places of, each with its type parameters, by what it is.
#[derive(Default)]
pub(super) struct LinkedOwners {
    pub(super) functions: HashMap<SymbolId, Vec<GenericParamId>>,
    impls: HashMap<SymbolId, Vec<GenericParamId>>,
    traits: HashMap<SymbolId, Vec<GenericParamId>>,
}

impl LinkedOwners {
    /// Those of the crates `krate` links: a free function, a trait impl or a trait. A parameter of
    /// a method of its own is none of them, and stands for any type.
    pub(super) fn of(krate: &Crate) -> Result<Self, String> {
        let mut owners = LinkedOwners::default();
        let mut seen = HashSet::new();
        // What the program keeps names those of them whose places another of its crates reads.
        let kept = krate
            .linked
            .iter()
            .flat_map(|linked| linked.addressed.every())
            .chain(krate.addressed.every());
        for ty in kept {
            let mut found = Vec::new();
            ty.collect_parameters(&mut found);
            for param in found {
                let ParamOwner::Item(owner) = param.owner else {
                    continue;
                };
                if owner.krate == krate.key || !seen.insert(owner) {
                    continue;
                }
                let Some(declaring) = krate
                    .linked
                    .iter()
                    .find(|candidate| candidate.key == owner.krate)
                else {
                    continue;
                };
                match declaring.items.item(owner)? {
                    Some(Item::Function(function)) if function.symbol == owner => {
                        owners
                            .functions
                            .insert(owner, type_parameters(&function.generics));
                    }
                    Some(Item::Impl(implementation))
                        if implementation.symbol == owner
                            && implementation.trait_ref.is_some() =>
                    {
                        owners
                            .impls
                            .insert(owner, type_parameters(&implementation.generics));
                    }
                    Some(Item::Trait(trait_item)) if trait_item.symbol == owner => {
                        owners
                            .traits
                            .insert(owner, type_parameters(&trait_item.generics));
                    }
                    Some(_) | None => {}
                }
            }
        }
        Ok(owners)
    }
}

/// What a walk of the crate finds of the impls it selects.
struct Selections<'params> {
    /// The type parameters of each impl whose instances are sought.
    params: &'params HashMap<SymbolId, Vec<GenericParamId>>,
    /// Those of each linked trait, `Self` first, which the proofs of it instance.
    traits: &'params HashMap<SymbolId, Vec<GenericParamId>>,
    found: HashMap<GenericParamId, Vec<Type>>,
    /// The impls and the traits instanced where no proof says.
    unknown: HashSet<SymbolId>,
}

impl Selections<'_> {
    /// `argument` is an instance of `param`, unless it is the parameter itself.
    fn instanced(&mut self, param: &GenericParamId, argument: &Type) {
        // A proof inside the item at its own parameter instances it at nothing new.
        if *argument == Type::Parameter(param.clone()) {
            return;
        }
        let instances = self.found.entry(param.clone()).or_default();
        if !instances.contains(argument) {
            instances.push(argument.clone());
        }
    }
}

impl References for Selections<'_> {
    fn symbol(&mut self, symbol: SymbolId) {
        // An impl named other than by a proof that selects it is instanced where none says.
        if self.params.contains_key(&symbol) {
            self.unknown.insert(symbol);
        }
    }

    fn selected(&mut self, proof: &Proof, implementation: SymbolId) {
        let traits = self.traits;
        if let TraitId::User(trait_symbol) = proof.trait_ref.trait_id
            && let Some(declared) = traits.get(&trait_symbol)
        {
            let written: Vec<&Type> = std::iter::once(&proof.trait_ref.self_ty)
                .chain(proof.trait_ref.types())
                .collect();
            if written.len() == declared.len() {
                for (param, argument) in declared.iter().zip(written) {
                    self.instanced(param, argument);
                }
            } else {
                self.unknown.insert(trait_symbol);
            }
        }
        let params = self.params;
        let Some(params) = params.get(&implementation) else {
            return;
        };
        if params.len() != proof.type_arguments.len() {
            self.unknown.insert(implementation);
            return;
        }
        for (param, argument) in params.iter().zip(&proof.type_arguments) {
            self.instanced(param, argument);
        }
    }
}

/// The instances of the type parameters of each trait impl of `krate` whose functions only the
/// crate reaches, where proofs alone select it, and of each impl and trait of `linked`.
pub(super) fn impl_instances(
    krate: &Crate,
    linked: &LinkedOwners,
) -> HashMap<GenericParamId, Vec<Type>> {
    let items = || krate.modules.iter().flat_map(|module| module.items.iter());
    let mut params: HashMap<SymbolId, Vec<GenericParamId>> = HashMap::new();
    for item in items() {
        if let Item::Impl(implementation) = item
            && implementation.trait_ref.is_some()
            && !implementation
                .functions
                .iter()
                .any(|function| function.reachable)
        {
            let types = type_parameters(&implementation.generics);
            if !types.is_empty() {
                params.insert(implementation.symbol, types);
            }
        }
    }
    params.extend(linked.impls.clone());
    let mut selections = Selections {
        params: &params,
        traits: &linked.traits,
        found: HashMap::new(),
        unknown: HashSet::new(),
    };
    for item in items() {
        item_symbols(item, &mut selections);
    }
    let Selections {
        mut found, unknown, ..
    } = selections;
    params
        .into_iter()
        .chain(linked.traits.clone())
        .filter(|(symbol, _)| !unknown.contains(symbol))
        .flat_map(|(_, params)| params)
        .map(|param| {
            let instances = found.remove(&param).unwrap_or_default();
            (param, instances)
        })
        .collect()
}

/// The instances of the type parameters of each trait of `krate` no other crate reaches, `Self`
/// first: what each impl of it the crate has writes for them.
pub(super) fn trait_instances(krate: &Crate) -> HashMap<GenericParamId, Vec<Type>> {
    let items = || krate.modules.iter().flat_map(|module| module.items.iter());
    let mut found: HashMap<GenericParamId, Vec<Type>> = HashMap::new();
    let mut unknown: HashSet<SymbolId> = HashSet::new();
    let mut params: HashMap<SymbolId, Vec<GenericParamId>> = HashMap::new();
    for item in items() {
        if let Item::Trait(trait_item) = item
            && !trait_item.reachable
        {
            params.insert(trait_item.symbol, type_parameters(&trait_item.generics));
        }
    }
    for item in items() {
        let Item::Impl(implementation) = item else {
            continue;
        };
        let Some(trait_ref) = &implementation.trait_ref else {
            continue;
        };
        let TraitId::User(trait_symbol) = trait_ref.trait_id else {
            continue;
        };
        let Some(declared) = params.get(&trait_symbol) else {
            continue;
        };
        let written: Vec<&Type> = std::iter::once(&trait_ref.self_ty)
            .chain(trait_ref.types())
            .collect();
        if written.len() != declared.len() {
            unknown.insert(trait_symbol);
            continue;
        }
        for (param, argument) in declared.iter().zip(written) {
            let instances = found.entry(param.clone()).or_default();
            if !instances.contains(argument) {
                instances.push(argument.clone());
            }
        }
    }
    params
        .into_iter()
        .filter(|(symbol, _)| !unknown.contains(symbol))
        .flat_map(|(_, params)| params)
        .map(|param| {
            let instances = found.remove(&param).unwrap_or_default();
            (param, instances)
        })
        .collect()
}
