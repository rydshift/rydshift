//! Where a callee takes what it is handed: a type it holds generic, or a function it takes as one.

use rydshift_ir::generics::GenericParamId;
use rydshift_ir::types::Type;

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
