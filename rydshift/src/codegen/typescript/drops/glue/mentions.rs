//! What a type's glue depends on: whether it has a glue function, and the types and
//! parameters it mentions that only its user can drop.

use crate::codegen::typescript::drops::shapes::{StdDrop, std_drop};
use crate::ir::generics::GenericParamId;
use crate::ir::types::{Captures, Type};

/// Whether a value of `ty` is dropped by calling the glue function of the type, and not by a
/// call on the value that the runtime answers.
pub(super) fn glue_function_drops(ty: &Type) -> bool {
    match ty {
        Type::Std(std_type, _) => match std_drop(*std_type) {
            StdDrop::Releases
            | StdDrop::Splices
            | StdDrop::Iterator
            | StdDrop::Boxed
            | StdDrop::Field => false,
            StdDrop::Nothing
            | StdDrop::Shared
            | StdDrop::Payload
            | StdDrop::OkOrError
            | StdDrop::Ready
            | StdDrop::Elements
            | StdDrop::Entries
            | StdDrop::Cell
            | StdDrop::RefCell
            | StdDrop::Lock
            | StdDrop::Opaque
            | StdDrop::Ends
            | StdDrop::VacantKey => true,
        },
        Type::Adt(_, _) | Type::Tuple(_) | Type::Array { .. } | Type::Slice(_) => true,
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
        Type::Reference { pointee, .. } => collect_opaque(pointee, found),
        Type::Slice(element) | Type::Array { element, .. } => collect_opaque(element, found),
        Type::Tuple(parts) | Type::Adt(_, parts) | Type::Std(_, parts) => {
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
            for (_, associated) in &object.associated {
                collect_opaque(associated, found);
            }
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Host(_) => {}
    }
}

/// The type parameters `ty` mentions, in the order it mentions them.
pub(super) fn type_parameters(ty: &Type, found: &mut Vec<GenericParamId>) {
    match ty {
        Type::Parameter(parameter) => {
            if !found.contains(parameter) {
                found.push(parameter.clone());
            }
        }
        Type::Reference { pointee, .. } => type_parameters(pointee, found),
        Type::Slice(element) | Type::Array { element, .. } => type_parameters(element, found),
        Type::Tuple(parts) | Type::Adt(_, parts) | Type::Std(_, parts) => {
            for part in parts {
                type_parameters(part, found);
            }
        }
        Type::Function {
            params,
            output,
            captures,
            ..
        } => {
            for param in params {
                type_parameters(param, found);
            }
            type_parameters(output, found);
            if let Captures::Owned(owned) = captures {
                for owned in owned {
                    type_parameters(owned, found);
                }
            }
        }
        Type::TraitObject(object) => {
            for (_, associated) in &object.associated {
                type_parameters(associated, found);
            }
        }
        Type::Projection { trait_ref, .. } => {
            type_parameters(&trait_ref.self_ty, found);
            for argument in &trait_ref.arguments {
                type_parameters(argument, found);
            }
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Host(_) => {}
    }
}
