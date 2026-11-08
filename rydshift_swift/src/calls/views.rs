//! The standard library's mutable views, `AsMut` and `BorrowMut`, by the impl their proof
//! selects.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::swift::Expression as SwiftExpression;
use crate::types::mutable_reference_is_object;

impl Lowering<'_, '_> {
    /// The view `proof` selects of `lent`, the `&mut` of what it views: the borrow itself where it
    /// views the same type, a window of a vector or an array viewed as a slice, the place a box
    /// holds, a string's text, and through a `&mut` what its referent's view gives, or for
    /// `BorrowMut` the referent itself.
    pub(super) fn mutable_view(
        &mut self,
        lent: SwiftExpression,
        view: ViewTrait,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some(viewed) = proof.trait_ref.arguments.first() else {
            self.module
                .error(span, "rydshift: a mutable view without what it views as");
            return None;
        };
        let self_type = &proof.trait_ref.self_ty;
        if self_type == viewed {
            return Some(lent);
        }
        if matches!(viewed, Type::Slice(_)) {
            return self.mutable_slice(lent, self_type, span);
        }
        if let Type::Std(StdType::Box, held) = self_type
            && held.first() == Some(viewed)
        {
            let place = lent.member("value");
            return if mutable_reference_is_object(viewed) {
                Some(place)
            } else {
                self.place_reference(place, viewed, span)
            };
        }
        if matches!(viewed, Type::Str) && matches!(self_type, Type::Std(StdType::String, _)) {
            return Some(lent.member("lentStr").call(Vec::new()));
        }
        // A `&mut` of a `&mut` reads the reference it holds: `BorrowMut` of it is that reference,
        // and `AsMut` of it is its referent's `AsMut`.
        if let Type::Reference {
            mutable: true,
            pointee,
        } = self_type
        {
            let referent = lent.member("value");
            if view == ViewTrait::BorrowMut && **pointee == *viewed {
                return Some(referent);
            }
            if view == ViewTrait::AsMut
                && let Some(forwarded) = proof.nested.iter().find(|nested| {
                    nested.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsMut))
                        && nested.trait_ref.self_ty == **pointee
                })
            {
                return self.mutable_view(referent, view, forwarded, span);
            }
        }
        self.module.error(
            span,
            "rydshift: a mutable view of the standard library's that no impl of it makes",
        );
        None
    }
}
