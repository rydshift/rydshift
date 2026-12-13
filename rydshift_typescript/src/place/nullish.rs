//! Which types `null` or `undefined` may be a value of, so that an option of one boxes what it
//! holds.

use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

pub(crate) fn may_be_nullish(ty: &Type) -> bool {
    match ty {
        Type::Unit
        | Type::Never
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_)
        | Type::RawPointer { .. } => true,
        Type::Reference { pointee, .. } => may_be_nullish(pointee),
        Type::Tuple(fields) => fields.is_empty(),
        Type::Std(
            StdType::Option
            | StdType::MaybeUninit
            | StdType::PhantomData
            | StdType::Stdout
            | StdType::StdoutLock
            | StdType::Stderr
            | StdType::StderrLock
            | StdType::Stdin
            | StdType::StdinLock,
            _,
        ) => true,
        Type::Std(
            StdType::Box | StdType::Pin | StdType::ManuallyDrop | StdType::UnsafeCell,
            arguments,
        ) => arguments.first().is_none_or(may_be_nullish),
        Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(_, _) => false,
    }
}
