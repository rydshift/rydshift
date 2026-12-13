//! What an impl of the crate's gives an associated type of its trait, for a type it is of.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::CrateIndex;
use crate::items::projected::instantiates;

impl CrateIndex<'_> {
    /// What the crate's impl of `bound`'s trait for its type gives as `associated`, at the
    /// arguments `bound` puts in the impl's type parameters where the impl is generic.
    pub(crate) fn given_by_impl(
        &self,
        bound: &TraitRef,
        associated: &AssociatedTypeId,
    ) -> Option<Type> {
        self.impls_of(bound.trait_id).find_map(|implementation| {
            let wanted: Vec<Type> = implementation
                .generics
                .params
                .iter()
                .map(|param| Type::Parameter(param.id.clone()))
                .collect();
            let mut found = vec![None; wanted.len()];
            let given_at = implementation.trait_ref.as_ref()?;
            let matches = instantiates(&given_at.self_ty, &bound.self_ty, &wanted, &mut found)
                && given_at
                    .types()
                    .zip(bound.types())
                    .all(|(declared, given)| instantiates(declared, given, &wanted, &mut found));
            if !matches {
                return None;
            }
            let value = implementation
                .associated_types
                .iter()
                .find(|value| value.id == *associated)?;
            Some(value.ty.with_parameters(&|parameter| {
                wanted
                    .iter()
                    .position(|wanted| *wanted == Type::Parameter(parameter.clone()))
                    .and_then(|position| found.get(position).cloned().flatten())
            }))
        })
    }

    /// What the crate's impl of `Iterator` for `ty` gives as its `Item`.
    pub(crate) fn iterator_item(&self, ty: &Type) -> Option<Type> {
        self.given_by_impl(
            &TraitRef {
                trait_id: TraitId::Std(StdTrait::Iterator),
                self_ty: ty.clone(),
                arguments: Vec::new(),
            },
            &AssociatedTypeId::Std(StdAssociatedType::Item),
        )
    }
}
