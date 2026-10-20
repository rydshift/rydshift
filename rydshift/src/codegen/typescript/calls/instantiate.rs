//! Substitution of concrete arguments into generic implementation types.

use crate::ir::types::{HostType, Type};

pub(in crate::codegen::typescript) fn instantiate_type(ty: &Type, arguments: &[Type]) -> Type {
    match ty {
        Type::Parameter(parameter) => arguments
            .get(parameter.index as usize)
            .cloned()
            .unwrap_or_else(|| ty.clone()),
        Type::Reference { mutable, pointee } => Type::Reference {
            mutable: *mutable,
            pointee: Box::new(instantiate_type(pointee, arguments)),
        },
        Type::Tuple(fields) => Type::Tuple(
            fields
                .iter()
                .map(|field| instantiate_type(field, arguments))
                .collect(),
        ),
        Type::Array { element, length } => Type::Array {
            element: Box::new(instantiate_type(element, arguments)),
            length: length.clone(),
        },
        Type::Slice(element) => Type::Slice(Box::new(instantiate_type(element, arguments))),
        Type::Adt(symbol, values) => Type::Adt(
            *symbol,
            values
                .iter()
                .map(|value| instantiate_type(value, arguments))
                .collect(),
        ),
        Type::Std(std_type, values) => Type::Std(
            *std_type,
            values
                .iter()
                .map(|value| instantiate_type(value, arguments))
                .collect(),
        ),
        Type::Host(HostType::Runtime {
            class,
            arguments: held,
        }) => Type::Host(HostType::Runtime {
            class: *class,
            arguments: held
                .iter()
                .map(|argument| instantiate_type(argument, arguments))
                .collect(),
        }),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Projection { .. } => ty.clone(),
    }
}
