//! A type written with an item's parameters, at the arguments a use gives them.

use rydshift_ir::generics::{GenericArgument, GenericParam, GenericParamKind};
use rydshift_ir::types::Type;

/// `ty`, a type written with the parameters `params`, at `arguments`.
pub(crate) fn substituted(ty: &Type, params: &[GenericParam], arguments: &[Type]) -> Type {
    // Arguments are of type parameters only: a const parameter is none of Swift's.
    ty.with_parameters(&|parameter| {
        params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .position(|param| param.id == *parameter)
            .and_then(|position| arguments.get(position))
            .cloned()
    })
}

/// `ty`, which names `params`, at `arguments`, each a type or a constant in its parameter's place.
pub(crate) fn substituted_arguments(
    ty: &Type,
    params: &[GenericParam],
    arguments: &[GenericArgument],
) -> Type {
    ty.with_arguments(&|parameter| {
        params
            .iter()
            .position(|param| param.id == *parameter)
            .and_then(|position| arguments.get(position))
            .cloned()
    })
}
