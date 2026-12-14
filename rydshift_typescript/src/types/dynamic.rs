//! Trait objects behind pointers. A trait object is a pair: the value and its vtable. A reference
//! or a box of one is the pair. A shared pointer, a cell, a lock or a struct whose value or last
//! field one is holds the pair there, as it holds any other value.

use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

/// The trait object `ty` is at runtime: itself, or behind references, boxes, pins and wrappers
/// that are the value they hold.
pub(crate) fn object_behind(ty: &Type) -> Option<&Type> {
    match ty {
        Type::TraitObject(_) => Some(ty),
        Type::Reference { pointee, .. } => object_behind(pointee),
        Type::Std(
            StdType::Box | StdType::Pin | StdType::ManuallyDrop | StdType::UnsafeCell,
            held,
        ) => held.first().and_then(object_behind),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::Adt(..)
        | Type::Host(_)
        | Type::Std(..) => None,
    }
}
