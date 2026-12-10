//! Type substitution for selected trait references.

use std::collections::HashSet;

use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::generics::{
    GenericArgument, GenericParam, GenericParamId, GenericParamKind, Generics, ProjectionEquality,
    TraitRef,
};
use rydshift_ir::item::Trait;
use rydshift_ir::types::Type;

use crate::TsCodegen;

pub(crate) fn substitute_trait_ref(
    trait_ref: &TraitRef,
    declaration: &Trait,
    selected: &TraitRef,
) -> TraitRef {
    trait_ref.with_arguments(&|parameter| trait_argument(parameter, declaration, selected))
}

pub(crate) fn substitute_trait_type(ty: &Type, declaration: &Trait, selected: &TraitRef) -> Type {
    ty.with_arguments(&|parameter| trait_argument(parameter, declaration, selected))
}

/// What `selected`, a reference to the trait `declaration` declares, gives its parameter
/// `parameter`: its `Self` the type, each other the argument in its place, a type or a constant.
fn trait_argument(
    parameter: &GenericParamId,
    declaration: &Trait,
    selected: &TraitRef,
) -> Option<GenericArgument> {
    if parameter.is_self {
        return Some(GenericArgument::Type(selected.self_ty.clone()));
    }
    let position = declaration
        .generics
        .params
        .iter()
        .filter(|param| !param.id.is_self)
        .position(|param| param.id == *parameter)?;
    selected.arguments.get(position).cloned()
}

pub(super) fn substitute_self(ty: &Type, self_ty: &Type) -> Type {
    ty.with_parameters(&|parameter| parameter.is_self.then(|| self_ty.clone()))
}

/// Whether `ty` names the `Self` of the trait it is written in.
pub(super) fn mentions_self(ty: &Type) -> bool {
    match ty {
        Type::Parameter(parameter) => parameter.is_self,
        Type::Reference { pointee, .. }
        | Type::RawPointer { pointee, .. }
        | Type::Slice(pointee) => mentions_self(pointee),
        Type::Tuple(types) | Type::Adt(_, types, _) | Type::Std(_, types) => {
            types.iter().any(mentions_self)
        }
        Type::Array { element, .. } => mentions_self(element),
        Type::Function { params, output, .. } => {
            params.iter().any(mentions_self) || mentions_self(output)
        }
        Type::Projection { trait_ref, .. } => {
            mentions_self(&trait_ref.self_ty) || trait_ref.types().any(mentions_self)
        }
        Type::Host(host) => host.arguments().iter().any(mentions_self),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::TraitObject(_) => false,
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
        projections: own
            .projections
            .iter()
            .map(|equality| ProjectionEquality {
                projection: renamed(&equality.projection, &renaming),
                value: renamed(&equality.value, &renaming),
            })
            .collect(),
    };
    (renamed, renaming)
}

/// `ty` with the parameters `renaming` renames.
pub(super) fn renamed(ty: &Type, renaming: &[(GenericParamId, GenericParamId)]) -> Type {
    ty.with_parameters(&|parameter| {
        renaming
            .iter()
            .find(|(from, _)| from == parameter)
            .map(|(_, to)| Type::Parameter(to.clone()))
    })
}

impl TsCodegen<'_, '_> {
    /// The supertraits, in order, through which the record of `from` reaches the record of `to`,
    /// a supertrait of its trait's or of one of those in turn. None where `to` is no such one.
    pub(crate) fn supertrait_path(
        &self,
        from: &TraitRef,
        to: &TraitRef,
    ) -> Option<Vec<SupertraitStep>> {
        self.supertrait_path_avoiding(from, to, &mut HashSet::new())
    }

    fn supertrait_path_avoiding(
        &self,
        from: &TraitRef,
        to: &TraitRef,
        visiting: &mut HashSet<TraitRef>,
    ) -> Option<Vec<SupertraitStep>> {
        if !visiting.insert(from.clone()) {
            return None;
        }
        let declaration = self.index.user_trait(from.trait_id)?;
        for (index, supertrait) in declaration.supertraits.iter().enumerate() {
            let step = SupertraitStep::to(&declaration.supertraits, index)?;
            let selected = substitute_trait_ref(supertrait, declaration, from);
            if &selected == to {
                return Some(vec![step]);
            }
            if let Some(mut rest) = self.supertrait_path_avoiding(&selected, to, visiting) {
                rest.insert(0, step);
                return Some(rest);
            }
        }
        None
    }
}

/// `trait_ref`, a bound of a standard trait's declaration of a method whose own parameters are
/// `own`'s, at `selected`, the trait's impl: its `Self` the impl's type, and each other
/// parameter of the trait's the impl's argument in its place, after `Self`.
pub(super) fn substitute_standard_trait_ref(
    trait_ref: &TraitRef,
    own: &Generics,
    selected: &TraitRef,
) -> TraitRef {
    trait_ref.map_types(|ty| {
        ty.with_parameters(&|parameter| {
            if parameter.is_self {
                return Some(selected.self_ty.clone());
            }
            if own.params.iter().any(|param| param.id == *parameter) {
                return None;
            }
            let argument = usize::try_from(parameter.index).ok()?.checked_sub(1)?;
            selected.types().nth(argument).cloned()
        })
    })
}

/// `generics`, a method's of `trait_item`, with what its bounds and equalities name of the trait's
/// `Self` and parameters as `bound` gives them.
pub(super) fn at_bound(generics: &Generics, trait_item: &Trait, bound: &TraitRef) -> Generics {
    Generics {
        params: generics.params.clone(),
        bounds: generics
            .bounds
            .iter()
            .map(|own| substitute_trait_ref(own, trait_item, bound))
            .collect(),
        projections: generics
            .projections
            .iter()
            .map(|equality| ProjectionEquality {
                projection: substitute_trait_type(&equality.projection, trait_item, bound),
                value: substitute_trait_type(&equality.value, trait_item, bound),
            })
            .collect(),
    }
}
