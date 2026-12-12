//! What the declaration of a trait names.

use super::bounds::{bound_symbols, generics_symbols};
use super::shapes::type_symbols;
use super::{References, expression_symbols, function_symbols};
use crate::generics::{GenericParamKind, ProjectionEquality};
use crate::item::{AssociatedTypeDeclaration, Trait};

/// A record of the trait holds those of its supertraits and of its associated types' bounds, and
/// each method and constant it requires, whose types it names whether or not anything calls them.
pub(super) fn trait_symbols(trait_item: &Trait, symbols: &mut dyn References) {
    for supertrait in &trait_item.supertraits {
        bound_symbols(supertrait, symbols);
    }
    generics_symbols(&trait_item.generics, symbols);
    for associated in &trait_item.associated_types {
        associated_symbols(associated, symbols);
    }
    for method in &trait_item.methods {
        generics_symbols(&method.generics, symbols);
        for ty in method.params.iter().chain([&method.output]) {
            type_symbols(ty, symbols);
        }
        if let Some(function) = &method.default {
            function_symbols(function, symbols);
        }
    }
    for constant in &trait_item.associated_constants {
        type_symbols(&constant.ty, symbols);
        if let Some(default) = &constant.default {
            expression_symbols(&default.body.value, symbols);
        }
    }
}

fn associated_symbols(associated: &AssociatedTypeDeclaration, symbols: &mut dyn References) {
    for param in &associated.own_params {
        match &param.kind {
            GenericParamKind::Type => {}
            GenericParamKind::Const(ty) => type_symbols(ty, symbols),
        }
    }
    for bound in associated.bounds.iter().chain(&associated.own_bounds) {
        bound_symbols(bound, symbols);
    }
    for ProjectionEquality { projection, value } in associated
        .projections
        .iter()
        .chain(&associated.own_projections)
    {
        type_symbols(projection, symbols);
        type_symbols(value, symbols);
    }
    if let Some(default) = &associated.default {
        type_symbols(default, symbols);
    }
}
