//! The bounds an associated type of a crate's trait is declared with, the standard library's
//! supertraits of each among them, which its record holds each as its own member.

use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType};

use super::super::super::TsCodegen;

impl TsCodegen<'_, '_> {
    /// The bounds `associated` is declared with in the trait `source` proves, one of the crate's.
    fn associated_bounds(&self, source: &Proof, associated: &AssociatedTypeId) -> &[TraitRef] {
        self.index
            .user_trait(source.trait_ref.trait_id)
            .and_then(|declaration| {
                declaration
                    .associated_types
                    .iter()
                    .find(|declared| declared.id == *associated)
            })
            .map_or(&[], |declared| &declared.bounds)
    }

    /// The position among `associated`'s declared bounds, in the trait `source` proves, of the
    /// standard library's supertrait `supertraits` reaches from the one at `bound_index`, where it
    /// is declared one of them. A bound implies another at its own arguments.
    pub(super) fn implied_bound(
        &self,
        source: &Proof,
        associated: &AssociatedTypeId,
        bound_index: usize,
        supertraits: &[SupertraitStep],
    ) -> Option<usize> {
        let reached = supertraits.last()?.trait_id;
        if !supertraits
            .iter()
            .all(|step| matches!(step.trait_id, TraitId::Std(_)))
        {
            return None;
        }
        let bounds = self.associated_bounds(source, associated);
        let from = bounds.get(bound_index)?;
        let TraitId::Std(_) = from.trait_id else {
            return None;
        };
        let reaches = |bound: &TraitRef| bound.trait_id == reached;
        bounds
            .iter()
            .position(|bound| reaches(bound) && bound.arguments == from.arguments)
            .or_else(|| bounds.iter().position(reaches))
    }

    /// The trait of the bound at `bound_index` of those `associated` is declared with in the trait
    /// `source` proves.
    pub(super) fn associated_bound_trait(
        &self,
        source: &Proof,
        associated: &AssociatedTypeId,
        bound_index: usize,
    ) -> Option<TraitId> {
        if let TraitId::User(_) = source.trait_ref.trait_id {
            return self
                .associated_bounds(source, associated)
                .get(bound_index)
                .map(|bound| bound.trait_id);
        }
        let AssociatedTypeId::Std(associated) = associated else {
            return None;
        };
        std_associated_bound(*associated)
    }
}

/// The trait the standard library binds `associated` by whose record the record of its trait keeps.
fn std_associated_bound(associated: StdAssociatedType) -> Option<TraitId> {
    Some(TraitId::Std(match associated {
        StdAssociatedType::IntoIter => StdTrait::Iterator,
        StdAssociatedType::Owned => StdTrait::View(ViewTrait::Borrow),
        StdAssociatedType::TryType => StdTrait::Try,
        StdAssociatedType::Residual => StdTrait::Residual,
        StdAssociatedType::Hasher => StdTrait::Hasher,
        StdAssociatedType::Content
        | StdAssociatedType::Err
        | StdAssociatedType::Error
        | StdAssociatedType::Item
        | StdAssociatedType::Output
        | StdAssociatedType::Target => return None,
    }))
}
