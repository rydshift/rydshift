//! The bounds an associated type of a crate's trait is declared with, the standard library's
//! supertraits of each among them, which its record holds each as its own member.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::types::AssociatedTypeId;

use super::super::super::TsCodegen;

impl TsCodegen<'_, '_> {
    /// The position among `associated`'s declared bounds, in the trait `source` proves, of the
    /// standard library's supertrait `supertraits` reaches, where it is declared one of them.
    pub(super) fn implied_bound(
        &self,
        source: &Proof,
        associated: &AssociatedTypeId,
        supertraits: &[TraitId],
    ) -> Option<usize> {
        let reached = *supertraits.last()?;
        if !supertraits
            .iter()
            .all(|step| matches!(step, TraitId::Std(_)))
        {
            return None;
        }
        let declaration = self.index.user_trait(source.trait_ref.trait_id)?;
        let declared = declaration
            .associated_types
            .iter()
            .find(|declared| declared.id == *associated)?;
        declared
            .bounds
            .iter()
            .position(|bound| bound.trait_id == reached)
    }
}
