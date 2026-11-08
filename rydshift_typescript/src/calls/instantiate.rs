//! Substitution of concrete arguments into generic implementation types.

use rydshift_ir::generics::{GenericParamKind, Generics};
use rydshift_ir::types::Type;

/// `ty`, written in the parameters of `generics`, with each type parameter replaced by the
/// argument at its place among them, wherever it is: in a projection, a function's types and a
/// trait object's too. Arguments are types alone, so a parameter's own index, which counts the
/// lifetimes before it, does not place it.
pub(crate) fn instantiate_type(ty: &Type, generics: &Generics, arguments: &[Type]) -> Type {
    ty.with_parameters(&|parameter| {
        generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .position(|param| param.id == *parameter)
            .and_then(|position| arguments.get(position))
            .cloned()
    })
}
