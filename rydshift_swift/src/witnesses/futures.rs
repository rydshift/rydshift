//! The witnesses of the standard impls of `Future`: the runtime's own futures', and those that
//! poll by the impl of what they reach, a `&mut`, a box, a pin and an `AssertUnwindSafe`.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types;

/// The name of each of the runtime's forwarding witnesses.
const FUTURE: &str = "Future";
const PINNED_FUTURE: &str = "PinnedFuture";

impl SwiftCodegen<'_> {
    /// The witness of the standard impl of `Future` that `proof` selects.
    pub(super) fn future_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let future = &proof.trait_ref.self_ty;
        // The runtime's own future is polled by its own `poll`.
        if let Some(output) = types::runtime_future_output(future) {
            return Some(Runtime::Polled.ty(vec![self.swift_type(output, Some(span))?]));
        }
        let Some(held) = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Future))
        else {
            return self.unsupported(
                Some(span),
                &format!(
                    "the standard library's impl of `{:?}`",
                    proof.trait_ref.trait_id
                ),
            );
        };
        let reached = if let Type::Std(StdType::Pin, pinned) = future {
            pinned.first()?
        } else {
            future
        };
        match reached {
            // A borrow Swift holds as the object it refers to is polled as the object is.
            Type::Reference {
                mutable: true,
                pointee,
            } if types::mutable_reference_is_object(pointee) => self.witness_type(held, span),
            Type::Reference { mutable: true, .. }
            | Type::Std(StdType::Box | StdType::AssertUnwindSafe, _) => Some(
                self.swift_type(reached, Some(span))?
                    .member(FUTURE, vec![self.witness_type(held, span)?]),
            ),
            // A pin of a pointer of the program's is what its `DerefMut` lends.
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { mutable: false, .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {
                let lending = self.nested_witness(proof, StdTrait::DerefMut, reached, span)?;
                Some(
                    Runtime::MutRef
                        .ty(vec![self.swift_type(reached, Some(span))?])
                        .member(PINNED_FUTURE, vec![lending, self.witness_type(held, span)?]),
                )
            }
        }
    }
}
