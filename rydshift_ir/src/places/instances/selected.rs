//! The types the crate instances the type parameters of its trait impls at, those the proofs that
//! select each impl name, and of its traits at, those its impls of each name, where no other crate
//! reaches the impl or the trait.

use std::collections::{HashMap, HashSet};

use crate::Crate;
use crate::call::{Proof, TraitId};
use crate::generics::{GenericParamId, GenericParamKind};
use crate::item::Item;
use crate::references::{References, item_symbols};
use crate::symbol::SymbolId;
use crate::types::Type;

/// What a walk of the crate finds of the impls it selects.
struct Selections<'params> {
    /// The type parameters of each impl whose instances are sought.
    params: &'params HashMap<SymbolId, Vec<GenericParamId>>,
    found: HashMap<GenericParamId, Vec<Type>>,
    /// The impls instanced where no proof says.
    unknown: HashSet<SymbolId>,
}

impl References for Selections<'_> {
    fn symbol(&mut self, symbol: SymbolId) {
        // An impl named other than by a proof that selects it is instanced where none says.
        if self.params.contains_key(&symbol) {
            self.unknown.insert(symbol);
        }
    }

    fn selected(&mut self, proof: &Proof, implementation: SymbolId) {
        let Some(params) = self.params.get(&implementation) else {
            return;
        };
        if params.len() != proof.type_arguments.len() {
            self.unknown.insert(implementation);
            return;
        }
        for (param, argument) in params.iter().zip(&proof.type_arguments) {
            // A proof inside the impl at its own parameter instances it at nothing new.
            if *argument == Type::Parameter(param.clone()) {
                continue;
            }
            let instances = self.found.entry(param.clone()).or_default();
            if !instances.contains(argument) {
                instances.push(argument.clone());
            }
        }
    }
}

/// The instances of the type parameters of each trait impl of `krate` whose functions only the
/// crate reaches, where proofs alone select it.
pub(super) fn impl_instances(krate: &Crate) -> HashMap<GenericParamId, Vec<Type>> {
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
            let types: Vec<GenericParamId> = implementation
                .generics
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Type))
                .map(|param| param.id.clone())
                .collect();
            if !types.is_empty() {
                params.insert(implementation.symbol, types);
            }
        }
    }
    let mut selections = Selections {
        params: &params,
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
            let types: Vec<GenericParamId> = trait_item
                .generics
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Type))
                .map(|param| param.id.clone())
                .collect();
            params.insert(trait_item.symbol, types);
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
