//! The witnesses of the standard library's `Deref`, `AsRef` and `Borrow` of a `Cow` handed beside
//! the witness of an impl of the crate's for every `Cow` of the same type parameter, written at the
//! `Value` that impl holds (`cow_forms.rs`), so generic code is handed one value for both.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::{PlacedName, Runtime};
use crate::swift::Type as SwiftType;

/// Whether `trait_id` is one by which a `Cow` lends what it borrows.
pub(super) fn cow_view(trait_id: TraitId) -> bool {
    matches!(
        trait_id,
        TraitId::Std(StdTrait::Deref | StdTrait::View(ViewTrait::AsRef | ViewTrait::Borrow))
    )
}

impl SwiftCodegen<'_> {
    /// The witness of `proof`, the standard library's `Deref`, `AsRef` or `Borrow` of a `Cow`, at
    /// the form the crate's impl for every `Cow` holds it at: where `kept`, of the `MutRef` of what
    /// it borrows, which says where what it lends lies as the driver laid that out, and otherwise
    /// of the value. None where a kept one has no layout, as the caller's form is then written.
    pub(super) fn formed_cow_view(
        &self,
        proof: &Proof,
        kept: bool,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let Type::Std(StdType::Cow, parts) = &proof.trait_ref.self_ty else {
            return None;
        };
        let [borrowed, owned] = parts.as_slice() else {
            return None;
        };
        let owning = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::ToOwned))?;
        let elements = match (kept, proof.elements.as_deref()) {
            (true, None) => return None,
            (_, elements) => elements,
        };
        let made = || {
            let owning = self.owned_witness(owning, span)?;
            let lent = self.swift_type(borrowed, Some(span))?;
            if !kept {
                let name = if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Deref) {
                    "Deref"
                } else {
                    "Viewed"
                };
                let owner = self.swift_type(owned, Some(span))?;
                return Some(
                    runtime_type(Runtime::Cow, vec![lent, owner]).member(name, vec![owning]),
                );
            }
            let laid = self.laid_kind(elements?, span)?;
            Some(if let Type::Slice(element) = borrowed {
                let element = self.swift_type(element, Some(span))?;
                runtime_type(
                    Runtime::Placed(PlacedName::CowLentRow),
                    vec![element, owning, laid],
                )
            } else {
                runtime_type(
                    Runtime::Placed(PlacedName::Cow),
                    vec![runtime_type(Runtime::MutRef, vec![lent]), owning, laid],
                )
            })
        };
        Some(made())
    }
}
