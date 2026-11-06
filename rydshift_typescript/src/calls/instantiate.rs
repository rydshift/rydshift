//! Substitution of concrete arguments into generic implementation types.

use rydshift_ir::types::Type;

/// `ty` with each type parameter replaced by the argument at its index, wherever it is: in a
/// projection, a function's types and a trait object's too.
pub(crate) fn instantiate_type(ty: &Type, arguments: &[Type]) -> Type {
    ty.with_parameters(&|parameter| {
        usize::try_from(parameter.index)
            .ok()
            .and_then(|index| arguments.get(index))
            .cloned()
    })
}
