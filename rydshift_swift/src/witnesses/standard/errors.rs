//! The witnesses of the standard library's `Error` of a box and of an `Arc`, which is an `Rc`:
//! the runtime's, over the impl of the error each points to.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The witness of the `Error` of `proof`'s type, a box or an `Arc`, by the impl of the error
    /// it points to, which its proof nests. One of a trait object is refused.
    pub(in crate::witnesses) fn pointer_error_witness(
        &self,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let held = &proof.trait_ref.self_ty;
        let Type::Std(_, pointed) = held else {
            return self.unsupported(
                Some(span),
                "the standard library's `Error` of this type handed on as a witness",
            );
        };
        if matches!(pointed.first(), Some(Type::TraitObject(_))) {
            return self.unsupported(
                Some(span),
                "the standard library's `Error` of a pointer to a trait object handed on as a witness",
            );
        }
        let Some(inner) = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Error))
        else {
            self.error(
                span,
                "rydshift: an impl of a generic type without its parameter's",
            );
            return None;
        };
        let inner = self.witness_type(inner, span)?;
        Some(
            self.swift_type(held, Some(span))?
                .member("Error", vec![inner]),
        )
    }
}
