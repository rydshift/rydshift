//! The steps from a trait to its supertraits that a proof reaches a bound through.

use super::{Proof, TraitId};
use crate::generics::TraitRef;

/// A supertrait stepped to from the trait before it: the one of `trait_id` at `place` among that
/// trait's supertraits of `trait_id`, which may be one at several arguments, as `From<u8>` and
/// `From<bool>`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct SupertraitStep {
    pub trait_id: TraitId,
    pub place: usize,
}

impl SupertraitStep {
    /// The step to a supertrait of a trait that has one of `trait_id`, as each of the standard
    /// library's does.
    pub const fn only(trait_id: TraitId) -> Self {
        Self { trait_id, place: 0 }
    }

    /// The step to the supertrait at `index` of `supertraits`, a trait's.
    pub fn to(supertraits: &[TraitRef], index: usize) -> Option<Self> {
        let (before, rest) = supertraits.split_at_checked(index)?;
        let trait_id = rest.first()?.trait_id;
        Some(Self {
            trait_id,
            place: before
                .iter()
                .filter(|supertrait| supertrait.trait_id == trait_id)
                .count(),
        })
    }

    /// The index in `supertraits`, those of the trait the step is from, of the one it is to.
    pub fn index_in(self, supertraits: &[TraitRef]) -> Option<usize> {
        supertraits
            .iter()
            .enumerate()
            .filter(|(_, supertrait)| supertrait.trait_id == self.trait_id)
            .map(|(index, _)| index)
            .nth(self.place)
    }

    /// The proof of the supertrait it is to of `proofs`, those a proof of the trait it is from
    /// carries of that trait's supertraits.
    pub fn proof_of(self, proofs: &[Proof]) -> Option<&Proof> {
        proofs
            .iter()
            .filter(|proof| proof.trait_ref.trait_id == self.trait_id)
            .nth(self.place)
    }
}
