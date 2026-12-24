//! The witnesses of a `Cow` whose borrow keeps where what it borrows lies (`borrow/PlacedCow.swift`).

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::places::{cow_borrowed, generic_cow};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::{PlacedName, Runtime};
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// Whether a `Cow` handed by value as `handed` to what is declared `declared` is handed as the
    /// `Cow` of the value it borrows: generic code holds a `Cow` of one of its type parameters so,
    /// unless it keeps where what that borrows lies, and the handed one's borrow keeps where what
    /// it borrows lies.
    pub(crate) fn plain_cow(&self, declared: &Type, handed: &Type) -> bool {
        let reference = |pointee: &Type| Type::Reference {
            mutable: false,
            pointee: Ty::new(pointee.clone()),
        };
        generic_cow(declared)
            && !cow_borrowed(declared).is_some_and(|param| self.held_reference(&reference(param)))
            && cow_borrowed(handed)
                .is_some_and(|borrowed| self.held_reference(&reference(borrowed)))
    }

    /// The type of a borrow of `borrowed` that keeps where it lies, where the crate holds it so.
    fn held_borrow(&self, borrowed: &Type, span: SpanId) -> Option<Option<SwiftType>> {
        let reference = Type::Reference {
            mutable: false,
            pointee: Ty::new(borrowed.clone()),
        };
        self.held_reference(&reference)
            .then(|| self.swift_type(&reference, Some(span)))
    }

    /// The witness of the `ToOwned` `proof` selects as a `Cow` of `borrowed` takes it: of the borrow
    /// the `Cow` holds.
    pub(crate) fn cow_owning(
        &self,
        borrowed: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let owning = self.owned_witness(proof, span)?;
        match self.held_borrow(borrowed, span) {
            Some(held) => Some(runtime_type(
                Runtime::Placed(PlacedName::HeldOwning),
                vec![held?, owning],
            )),
            None => Some(owning),
        }
    }

    /// The witness of `proof`, an impl for what a `Cow` borrows, for the borrow the `Cow` holds: the
    /// standard library's for a reference to it, where that keeps its place.
    pub(super) fn cow_borrow_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let reference = |ty: &Type| Type::Reference {
            mutable: false,
            pointee: Ty::new(ty.clone()),
        };
        let borrow = reference(&proof.trait_ref.self_ty);
        if !self.held_reference(&borrow) {
            return self.witness_type(proof, span);
        }
        let compared = proof.trait_ref.types().map(reference).collect();
        let of_borrow = TraitRef::of_types(proof.trait_ref.trait_id, borrow, compared);
        self.witness_type(&Proof::standard(of_borrow, vec![proof.clone()]), span)
    }

    /// `own`, a conversion of the standard library's from or to a `Cow` that borrows by value, for
    /// `cow`, one whose borrow keeps its place.
    pub(super) fn cow_conversion(
        &self,
        own: SwiftType,
        cow: &Type,
        name: PlacedName,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Type::Std(StdType::Cow, parts) = cow else {
            return Some(own);
        };
        match self.held_borrow(parts.first()?, span) {
            Some(held) => Some(runtime_type(Runtime::Placed(name), vec![held?, own])),
            None => Some(own),
        }
    }

    /// The witness of the `Deref`, `AsRef` or `Borrow` `proof` selects of a `Cow`, where its borrow
    /// keeps its place. Until the crate holds it so, the borrow is noted as one that must.
    pub(super) fn placed_cow_witness(
        &self,
        proof: &Proof,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let Type::Std(StdType::Cow, parts) = &proof.trait_ref.self_ty else {
            return None;
        };
        let elements = proof.elements.as_deref()?;
        let borrowed = parts.first()?;
        let owning = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::ToOwned))?;
        let Some(held) = self.held_borrow(borrowed, span) else {
            self.context
                .addresses
                .borrow_mut()
                .through(borrowed.clone(), borrowed.clone());
            return None;
        };
        let made = || {
            let held = held?;
            let owning = self.owned_witness(owning, span)?;
            let laid = self.laid_kind(elements, span)?;
            Some(if let Type::Slice(element) = borrowed {
                let element = self.swift_type(element, Some(span))?;
                runtime_type(
                    Runtime::Placed(PlacedName::CowRow),
                    vec![element, owning, laid],
                )
            } else {
                runtime_type(Runtime::Placed(PlacedName::Cow), vec![held, owning, laid])
            })
        };
        Some(made())
    }
}
