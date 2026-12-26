//! What the references that name type parameters refer to in what an impl or a function declares,
//! beside what each is where the declaration is used.

use super::{Function, Impl};
use crate::generics::{GenericParam, GenericParamId, GenericParamKind, Generics};
use crate::types::Type;

impl Impl {
    /// What each shared reference that names a type parameter refers to in the types code holding
    /// the trait's parameters has of this impl: the type it is for, what its trait is at, and what
    /// it declares the associated types as; with the type that is at `arguments`, the impl's type
    /// arguments.
    pub fn handed_references(&self, arguments: &[Type]) -> Vec<(Type, Type)> {
        let Some(trait_ref) = &self.trait_ref else {
            return Vec::new();
        };
        let declared = self
            .associated_types
            .iter()
            .map(|associated| &associated.ty);
        let types = std::iter::once(&trait_ref.self_ty)
            .chain(trait_ref.types())
            .chain(declared);
        references_at(types, self.generics.params.iter(), arguments)
    }
}

impl Function {
    /// What each shared reference that names a type parameter refers to in what this function
    /// takes and gives; with the type that is at `arguments`, the type arguments of `parent`, the generics it
    /// is declared within, and of its own.
    pub fn passed_references(
        &self,
        parent: Option<&Generics>,
        arguments: &[Type],
    ) -> Vec<(Type, Type)> {
        let params = parent
            .into_iter()
            .chain(std::iter::once(&self.generics))
            .flat_map(|generics| &generics.params);
        let taken = self.parameter_types();
        let types = taken
            .iter()
            .map(AsRef::as_ref)
            .chain(std::iter::once(&self.output));
        references_at(types, params, arguments)
    }
}

/// What each shared reference that names a type parameter refers to in `types`, with the type that is
/// where each type parameter of `params` is what `arguments` has at its place.
fn references_at<'ty, 'item>(
    types: impl Iterator<Item = &'ty Type>,
    params: impl Iterator<Item = &'item GenericParam>,
    arguments: &[Type],
) -> Vec<(Type, Type)> {
    let mut referred = Vec::new();
    for ty in types {
        ty.shared_pointees(&mut referred);
    }
    let given: Vec<(&GenericParamId, &Type)> = params
        .filter(|param| matches!(param.kind, GenericParamKind::Type))
        .map(|param| &param.id)
        .zip(arguments)
        .collect();
    let at = |id: &GenericParamId| {
        let found = given.iter().find(|(param, _)| *param == id);
        found.map(|(_, argument)| (*argument).clone())
    };
    referred
        .into_iter()
        .filter(Type::mentions_parameters)
        .map(|pointee| {
            let actual = pointee.with_parameters(&at);
            (pointee, actual)
        })
        .collect()
}
