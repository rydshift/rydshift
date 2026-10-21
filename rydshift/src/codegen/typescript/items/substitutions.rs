//! Type substitution for selected trait references.

use crate::ir::generics::{GenericParam, GenericParamId, GenericParamKind, Generics, TraitRef};
use crate::ir::item::Trait;
use crate::ir::types::{Captures, HostType, Type};

pub(super) fn substitute_trait_ref(
    trait_ref: &TraitRef,
    declaration: &Trait,
    selected: &TraitRef,
) -> TraitRef {
    trait_ref.map_types(|ty| substitute_trait_type(ty, declaration, selected))
}

pub(in crate::codegen::typescript) fn substitute_trait_type(
    ty: &Type,
    declaration: &Trait,
    selected: &TraitRef,
) -> Type {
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
    substitute_types(ty, &|ty| {
        if let Type::Parameter(parameter) = ty {
            replace(parameter)
        } else {
            None
        }
    })
}

/// `ty` with each type in it that `replace` gives a replacement for replaced, outermost first.
pub(in crate::codegen::typescript) fn substitute_types(
    ty: &Type,
    replace: &impl Fn(&Type) -> Option<Type>,
) -> Type {
    if let Some(replaced) = replace(ty) {
        return replaced;
    }
    match ty {
        Type::Parameter(_) => ty.clone(),
        Type::Reference { mutable, pointee } => Type::Reference {
            mutable: *mutable,
            pointee: Box::new(substitute_types(pointee, replace)),
        },
        Type::Tuple(fields) => Type::Tuple(
            fields
                .iter()
                .map(|field| substitute_types(field, replace))
                .collect(),
        ),
        Type::Array { element, length } => Type::Array {
            element: Box::new(substitute_types(element, replace)),
            length: length.clone(),
        },
        Type::Slice(element) => Type::Slice(Box::new(substitute_types(element, replace))),
        Type::Function {
            params,
            output,
            captures,
            cloning,
        } => Type::Function {
            params: params
                .iter()
                .map(|param| substitute_types(param, replace))
                .collect(),
            output: Box::new(substitute_types(output, replace)),
            captures: match captures {
                Captures::Owned(owned) => Captures::Owned(
                    owned
                        .iter()
                        .map(|owned| substitute_types(owned, replace))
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
                .map(|argument| substitute_types(argument, replace))
                .collect(),
        ),
        Type::Std(std_type, arguments) => Type::Std(
            *std_type,
            arguments
                .iter()
                .map(|argument| substitute_types(argument, replace))
                .collect(),
        ),
        Type::Projection {
            trait_ref,
            associated,
        } => Type::Projection {
            trait_ref: Box::new(trait_ref.map_types(|ty| substitute_types(ty, replace))),
            associated: associated.clone(),
        },
        Type::Host(HostType::Runtime { class, arguments }) => Type::Host(HostType::Runtime {
            class: *class,
            arguments: arguments
                .iter()
                .map(|argument| substitute_types(argument, replace))
                .collect(),
        }),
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
        Type::Host(HostType::Runtime { arguments, .. }) => arguments.iter().any(mentions_self),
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

/// `own`, the generics of a method, with each of its type parameters whose name `outer`
/// already gives a parameter renamed apart, and the renaming: a member of a record whose types
/// name the parameters around it must not declare one that hides them.
pub(super) fn renamed_apart(
    own: &Generics,
    outer: &[GenericParamId],
) -> (Generics, Vec<(GenericParamId, GenericParamId)>) {
    let mut taken: Vec<String> = outer
        .iter()
        .map(|parameter| parameter.name.clone())
        .chain(own.params.iter().map(|param| param.id.name.clone()))
        .collect();
    let mut renaming = Vec::new();
    for param in &own.params {
        if !matches!(param.kind, GenericParamKind::Type)
            || !outer
                .iter()
                .any(|parameter| parameter.name == param.id.name)
        {
            continue;
        }
        let mut name = param.id.name.clone();
        while taken.contains(&name) {
            name.push('_');
        }
        taken.push(name.clone());
        renaming.push((
            param.id.clone(),
            GenericParamId {
                name,
                ..param.id.clone()
            },
        ));
    }
    let renamed = Generics {
        params: own
            .params
            .iter()
            .map(|param| GenericParam {
                id: renaming
                    .iter()
                    .find(|(from, _)| *from == param.id)
                    .map_or_else(|| param.id.clone(), |(_, to)| to.clone()),
                ..param.clone()
            })
            .collect(),
        bounds: own
            .bounds
            .iter()
            .map(|bound| bound.map_types(|ty| renamed(ty, &renaming)))
            .collect(),
        projections: own.projections.clone(),
    };
    (renamed, renaming)
}

/// `ty` with the parameters `renaming` renames.
pub(super) fn renamed(ty: &Type, renaming: &[(GenericParamId, GenericParamId)]) -> Type {
    substitute_parameters(ty, &|parameter| {
        renaming
            .iter()
            .find(|(from, _)| from == parameter)
            .map(|(_, to)| Type::Parameter(to.clone()))
    })
}
