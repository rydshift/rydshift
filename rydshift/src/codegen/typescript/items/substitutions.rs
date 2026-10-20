//! Type substitution for selected trait references.

use crate::ir::generics::{GenericParamId, GenericParamKind, TraitRef};
use crate::ir::item::Trait;
use crate::ir::types::{Captures, Type};

pub(super) fn substitute_trait_ref(
    trait_ref: &TraitRef,
    declaration: &Trait,
    selected: &TraitRef,
) -> TraitRef {
    trait_ref.map_types(|ty| substitute_trait_type(ty, declaration, selected))
}

pub(super) fn substitute_trait_type(ty: &Type, declaration: &Trait, selected: &TraitRef) -> Type {
    substitute_parameters(ty, &|parameter| {
        if parameter.is_self {
            return Some(selected.self_ty.clone());
        }
        let position = declaration
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .position(|param| param.id == *parameter)?;
        // The first type parameter of a trait is its `Self`.
        match position.checked_sub(1) {
            None => Some(selected.self_ty.clone()),
            Some(argument) => selected.arguments.get(argument).cloned(),
        }
    })
}

pub(super) fn substitute_self(ty: &Type, self_ty: &Type) -> Type {
    substitute_parameters(ty, &|parameter| parameter.is_self.then(|| self_ty.clone()))
}

pub(in crate::codegen::typescript) fn substitute_parameters(
    ty: &Type,
    replace: &impl Fn(&GenericParamId) -> Option<Type>,
) -> Type {
    match ty {
        Type::Parameter(parameter) => replace(parameter).unwrap_or_else(|| ty.clone()),
        Type::Reference { mutable, pointee } => Type::Reference {
            mutable: *mutable,
            pointee: Box::new(substitute_parameters(pointee, replace)),
        },
        Type::Tuple(fields) => Type::Tuple(
            fields
                .iter()
                .map(|field| substitute_parameters(field, replace))
                .collect(),
        ),
        Type::Array { element, length } => Type::Array {
            element: Box::new(substitute_parameters(element, replace)),
            length: length.clone(),
        },
        Type::Slice(element) => Type::Slice(Box::new(substitute_parameters(element, replace))),
        Type::Function {
            params,
            output,
            captures,
            cloning,
        } => Type::Function {
            params: params
                .iter()
                .map(|param| substitute_parameters(param, replace))
                .collect(),
            output: Box::new(substitute_parameters(output, replace)),
            captures: match captures {
                Captures::Owned(owned) => Captures::Owned(
                    owned
                        .iter()
                        .map(|owned| substitute_parameters(owned, replace))
                        .collect(),
                ),
                Captures::None => Captures::None,
                Captures::Unknown => Captures::Unknown,
            },
            cloning: *cloning,
        },
        Type::Adt(symbol, arguments) => Type::Adt(
            *symbol,
            arguments
                .iter()
                .map(|argument| substitute_parameters(argument, replace))
                .collect(),
        ),
        Type::Std(std_type, arguments) => Type::Std(
            *std_type,
            arguments
                .iter()
                .map(|argument| substitute_parameters(argument, replace))
                .collect(),
        ),
        Type::Projection {
            trait_ref,
            associated,
        } => Type::Projection {
            trait_ref: Box::new(trait_ref.map_types(|ty| substitute_parameters(ty, replace))),
            associated: associated.clone(),
        },
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::TraitObject(_)
        | Type::Host(_) => ty.clone(),
    }
}

/// Whether `ty` names the `Self` of the trait it is written in.
pub(super) fn mentions_self(ty: &Type) -> bool {
    match ty {
        Type::Parameter(parameter) => parameter.is_self,
        Type::Reference { pointee, .. } | Type::Slice(pointee) => mentions_self(pointee),
        Type::Tuple(types) | Type::Adt(_, types) | Type::Std(_, types) => {
            types.iter().any(mentions_self)
        }
        Type::Array { element, .. } => mentions_self(element),
        Type::Function { params, output, .. } => {
            params.iter().any(mentions_self) || mentions_self(output)
        }
        Type::Projection { trait_ref, .. } => {
            mentions_self(&trait_ref.self_ty) || trait_ref.arguments.iter().any(mentions_self)
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::TraitObject(_)
        | Type::Host(_) => false,
    }
}
