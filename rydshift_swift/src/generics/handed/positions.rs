//! Where a callee takes what it is handed: a type it holds generic, or a function it takes as one.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::Type;

use super::{Callee, callee_bounds};

/// Whether a parameter of `declared` type is where Swift holds a value as a generic type: a type
/// parameter other than one of `erased`, which the callee takes as a function, or a projection,
/// or a borrow of one.
pub(super) fn generic_position(declared: &Type, erased: &[&GenericParamId]) -> bool {
    match declared {
        Type::Parameter(param) => !erased.contains(&param),
        Type::Projection { .. } => true,
        Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
            generic_position(pointee, erased)
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Function { .. }
        | Type::Host(_) => false,
    }
}

/// Whether `declared` is a parameter the callee takes as a function, `erased`, or a borrow of one:
/// an object whose trait has a function supertrait is handed there as the function it holds.
pub(super) fn function_position(declared: &Type, erased: &[&GenericParamId]) -> bool {
    match declared {
        Type::Parameter(param) => erased.contains(&param),
        Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
            function_position(pointee, erased)
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Projection { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Function { .. }
        | Type::Host(_) => false,
    }
}

/// The type parameters of `callee` bound by `Deref` or `DerefMut`, through which it may call an
/// `AssertUnwindSafe` of a callable.
pub(super) fn asserted_params(callee: &Callee<'_>) -> Vec<GenericParamId> {
    callee_bounds(callee)
        .filter(|bound| {
            matches!(
                bound.trait_id,
                TraitId::Std(StdTrait::Deref | StdTrait::DerefMut)
            )
        })
        .filter_map(|bound| {
            if let Type::Parameter(param) = &bound.self_ty {
                Some(param.clone())
            } else {
                None
            }
        })
        .collect()
}

/// The type of the function value among `argument_types` handed for `param`, a parameter `callee`
/// takes as a function: one that reports its own place takes no location, where the function the
/// call names takes its caller's.
pub(super) fn handed_function(
    callee: &Callee<'_>,
    argument_types: &[&Type],
    param: &GenericParamId,
) -> Option<Type> {
    callee
        .params
        .iter()
        .zip(argument_types)
        .find(|(declared, argument)| {
            matches!(&***declared, Type::Parameter(taken) if taken == param)
                && matches!(argument, Type::Function { .. })
        })
        .map(|(_, argument)| (*argument).clone())
}
