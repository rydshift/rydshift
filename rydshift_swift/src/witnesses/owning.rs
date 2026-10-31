//! The witnesses of the standard library's impls of the traits that make an owned value of a
//! borrowed one: `ToString`, which writes the value through its `Display`, and `ToOwned`.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The witness of the standard library's `ToString` that `proof` selects: its blanket impl,
    /// which writes the value through the `Display` it is bound by. Its specializations write
    /// the same text.
    pub(super) fn witness_to_string(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let Some(display) = proof.nested.iter().find(|nested| {
            nested.trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Display))
        }) else {
            return self.unsupported(
                Some(span),
                "the standard library's `ToString` of this type handed on as a witness",
            );
        };
        Some(runtime_type(
            Runtime::Displayed,
            vec![self.witness_type(display, span)?],
        ))
    }

    /// The witness of the standard library's `ToOwned` that `proof` selects: a `str`'s makes a
    /// `String`, and any other's is the runtime's of its `Clone`. Generic code hands it no drop of
    /// what a clone that panics leaves made, so a slice of values with a destructor is refused.
    pub(super) fn witness_to_owned(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let held = &proof.trait_ref.self_ty;
        if *held == Type::Str {
            return Some(runtime_type(Runtime::Str, Vec::new()).member("ToOwned", Vec::new()));
        }
        if let Type::Slice(element) = held
            && self.has_glue(element, span)?
        {
            return self.unsupported(
                Some(span),
                "the standard library's `ToOwned` of a slice of values with a destructor handed on as a witness",
            );
        }
        self.owned_witness(proof, span)
    }
}
