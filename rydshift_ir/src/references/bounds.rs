//! The traits an item's bounds name, whose records its code is handed.

use crate::call::TraitId;
use crate::generics::{GenericParamKind, Generics, TraitRef};

use super::References;
use super::shapes::type_symbols;

/// The traits `generics` bounds its parameters by, whose records its code is handed and whose
/// record types its signature names, and the types the bounds and the const parameters name.
pub fn generics_symbols(generics: &Generics, symbols: &mut dyn References) {
    for param in &generics.params {
        if let GenericParamKind::Const(ty) = &param.kind {
            type_symbols(ty, symbols);
        }
    }
    for bound in &generics.bounds {
        bound_symbols(bound, symbols);
    }
}

pub(super) fn bound_symbols(bound: &TraitRef, symbols: &mut dyn References) {
    if let TraitId::User(symbol) = bound.trait_id {
        symbols.symbol(symbol);
    }
    type_symbols(&bound.self_ty, symbols);
    for argument in bound.types() {
        type_symbols(argument, symbols);
    }
}
