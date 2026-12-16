//! What a type's glue depends on: whether it has a glue function, and the types and
//! parameters it mentions that only its user can drop.

use rydshift_ir::types::{Captures, ObjectBinding, Type};

use crate::drops::shapes::{StdDrop, std_drop};

/// Whether a value of `ty` is dropped by calling the glue function of the type, and not by a
/// call on the value that the runtime answers.
pub(super) fn glue_function_drops(ty: &Type) -> bool {
    match ty {
        Type::Std(std_type, _) => match std_drop(*std_type) {
            StdDrop::Releases
            | StdDrop::Splices
            | StdDrop::Erased
            | StdDrop::Iterator
            | StdDrop::Boxed
            | StdDrop::Field => false,
            StdDrop::Nothing
            | StdDrop::Shared
            | StdDrop::Payload
            | StdDrop::OkOrError
            | StdDrop::Tagged
            | StdDrop::Elements
            | StdDrop::Entries
            | StdDrop::Table
            | StdDrop::Cell
            | StdDrop::RefCell
            | StdDrop::Once
            | StdDrop::Lazy
            | StdDrop::Members(_)
            | StdDrop::Flushes(_)
            | StdDrop::Lock
            | StdDrop::Poisoned
            | StdDrop::TryLocked
            | StdDrop::Ends
            | StdDrop::VacantKey
            | StdDrop::Closes
            | StdDrop::Wakes => true,
        },
        Type::Adt(..) | Type::Tuple(_) | Type::Array { .. } | Type::Slice(_) => true,
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_) => false,
    }
}

/// The types `ty` mentions that only its user can drop: each type parameter and each associated
/// type, in the order it mentions them.
pub(super) fn opaque_types(ty: &Type) -> Vec<Type> {
    let mut found = Vec::new();
    collect_opaque(ty, &mut found);
    found
}

fn collect_opaque(ty: &Type, found: &mut Vec<Type>) {
    match ty {
        Type::Parameter(_) | Type::Projection { .. } => {
            if !found.contains(ty) {
                found.push(ty.clone());
            }
        }
        Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
            collect_opaque(pointee, found)
        }
        Type::Slice(element) | Type::Array { element, .. } => collect_opaque(element, found),
        Type::Tuple(parts) | Type::Adt(_, parts, _) | Type::Std(_, parts) => {
            for part in parts {
                collect_opaque(part, found);
            }
        }
        Type::Function {
            params,
            output,
            captures,
            ..
        } => {
            for param in params {
                collect_opaque(param, found);
            }
            collect_opaque(output, found);
            if let Captures::Owned(owned) = captures {
                for owned in owned {
                    collect_opaque(owned, found);
                }
            }
        }
        Type::TraitObject(object) => {
            for argument in object.types() {
                collect_opaque(argument, found);
            }
            for named in object.associated.iter().flat_map(ObjectBinding::types) {
                collect_opaque(named, found);
            }
        }
        Type::Host(host) => {
            for argument in host.arguments() {
                collect_opaque(argument, found);
            }
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_) => {}
    }
}
