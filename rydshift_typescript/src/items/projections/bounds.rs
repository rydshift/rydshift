//! The associated types the records of a function's bounds are written with.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{Generics, TraitRef};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::place_projection;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::super::TsCodegen;
use super::super::super::calls::records::members::runtime_bound;
use super::super::substitutions::substitute_trait_ref;
use super::{NESTED_BOUNDS, collect_projections};

impl TsCodegen<'_, '_> {
    /// The associated types the dictionary of `bound` is written with: every one of a trait
    /// of this crate, and the one a standard trait's methods return.
    pub(crate) fn dictionary_projections(&self, bound: &TraitRef) -> Vec<Type> {
        let returned = |associated: StdAssociatedType| vec![AssociatedTypeId::Std(associated)];
        let associated: Vec<AssociatedTypeId> = if let TraitId::User(_) = bound.trait_id {
            self.index
                .user_trait(bound.trait_id)
                .map(|declaration| {
                    declaration
                        .associated_types
                        .iter()
                        .map(|associated| associated.id.clone())
                        .collect()
                })
                .unwrap_or_default()
        } else if matches!(
            bound.trait_id,
            TraitId::Std(
                StdTrait::Binary(_)
                    | StdTrait::Unary(_)
                    | StdTrait::Index
                    | StdTrait::SliceIndex
                    | StdTrait::Future
            )
        ) {
            returned(StdAssociatedType::Output)
        } else if bound.trait_id == TraitId::Std(StdTrait::Iterator) {
            returned(StdAssociatedType::Item)
        } else if bound.trait_id == TraitId::Std(StdTrait::IntoIterator) {
            vec![
                AssociatedTypeId::Std(StdAssociatedType::Item),
                AssociatedTypeId::Std(StdAssociatedType::IntoIter),
            ]
        } else if bound.trait_id == TraitId::Std(StdTrait::FromStr) {
            returned(StdAssociatedType::Err)
        } else if bound.trait_id == TraitId::Std(StdTrait::ToOwned) {
            returned(StdAssociatedType::Owned)
        } else if bound.trait_id == TraitId::Std(StdTrait::BuildHasher) {
            returned(StdAssociatedType::Hasher)
        } else if matches!(
            bound.trait_id,
            TraitId::Std(StdTrait::TryFrom | StdTrait::TryInto)
        ) {
            returned(StdAssociatedType::Error)
        } else if bound.trait_id == TraitId::Std(StdTrait::Try) {
            vec![
                AssociatedTypeId::Std(StdAssociatedType::Output),
                AssociatedTypeId::Std(StdAssociatedType::Residual),
            ]
        } else if bound.trait_id == TraitId::Std(StdTrait::Residual) {
            returned(StdAssociatedType::TryType)
        } else if let Some(borrowed) = place_projection(bound) {
            // What the method borrows is named by the supertrait that declares it.
            return vec![borrowed];
        } else {
            Vec::new()
        };
        associated
            .into_iter()
            .map(|associated| Type::Projection {
                trait_ref: Box::new(bound.clone()),
                associated,
            })
            .collect()
    }

    /// The associated types the signature of a function with these bounds mentions through
    /// its dictionaries, beside the ones its own types name.
    pub(crate) fn bound_projections(&self, parent: Option<&Generics>, own: &Generics) -> Vec<Type> {
        let mut found = Vec::new();
        for bound in parent
            .into_iter()
            .flat_map(|generics| &generics.bounds)
            .chain(&own.bounds)
            .filter(|bound| runtime_bound(bound.trait_id))
        {
            self.collect_dictionary_projections(bound, &mut found, NESTED_BOUNDS);
        }
        found
    }

    /// The associated types a record of `bound` is written with, as far as `NESTED_BOUNDS`
    /// follows its trait's supertraits and the bounds it declares on its associated types.
    pub(crate) fn record_projections(&self, bound: &TraitRef) -> Vec<Type> {
        let mut found = Vec::new();
        self.collect_dictionary_projections(bound, &mut found, NESTED_BOUNDS);
        found
    }

    /// The associated types the dictionary of `bound` is written with, and those of the
    /// records it keeps for its trait's supertraits and for the bounds its trait declares on its
    /// associated types.
    fn collect_dictionary_projections(
        &self,
        bound: &TraitRef,
        found: &mut Vec<Type>,
        depth: usize,
    ) {
        collect_projections(&bound.self_ty, found);
        for argument in bound.types() {
            collect_projections(argument, found);
        }
        found.extend(self.dictionary_projections(bound));
        let (Some(declaration), Some(deeper)) =
            (self.index.user_trait(bound.trait_id), depth.checked_sub(1))
        else {
            return;
        };
        for supertrait in &declaration.supertraits {
            if runtime_bound(supertrait.trait_id) {
                let selected = substitute_trait_ref(supertrait, declaration, bound);
                self.collect_dictionary_projections(&selected, found, deeper);
            }
        }
        for associated in &declaration.associated_types {
            for associated_bound in &associated.bounds {
                // The projections of a bound with associated types of its own are read from the
                // object of its types, which the nested pair holds (`types_objects`).
                let nested = associated.own_params.is_empty() && self.typed_bound(associated_bound);
                if runtime_bound(associated_bound.trait_id) && !nested {
                    let selected = substitute_trait_ref(associated_bound, declaration, bound);
                    self.collect_dictionary_projections(&selected, found, deeper);
                }
            }
        }
    }
}
