//! A trait's declaration of a method, named as an impl's own of it names its parameters.

use rydshift_ir::generics::{GenericParam, GenericParamId, Generics, ProjectionEquality};
use rydshift_ir::types::Type;

/// `declaration`, a trait's generics of a method, with each of its parameters named as the
/// parameter of `own`, the impl's method's, in its place.
pub(super) fn own_named(declaration: &Generics, own: &Generics) -> Generics {
    let named = |parameter: &GenericParamId| {
        let position = declaration
            .params
            .iter()
            .position(|candidate| candidate.id == *parameter)?;
        own.params
            .get(position)
            .map(|written| Type::Parameter(written.id.clone()))
    };
    Generics {
        params: declaration
            .params
            .iter()
            .zip(own.params.iter().map(Some).chain(std::iter::repeat(None)))
            .map(|(declared, written)| GenericParam {
                id: written.map_or_else(|| declared.id.clone(), |written| written.id.clone()),
                ..declared.clone()
            })
            .collect(),
        bounds: declaration
            .bounds
            .iter()
            .map(|bound| bound.map_types(|ty| ty.with_parameters(&named)))
            .collect(),
        projections: declaration
            .projections
            .iter()
            .map(|equality| ProjectionEquality {
                projection: equality.projection.with_parameters(&named),
                value: equality.value.with_parameters(&named),
            })
            .collect(),
    }
}
