//! The standard witnesses of `Pin<Pointer>`: the pointer's for cloning and formatting, its address
//! included, and the pointed value's through `Deref` for comparison and hashing.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::{Witnessed, runtime_type};
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    pub(super) fn pin_witness(
        &self,
        witnessed: Witnessed,
        arguments: &[Type],
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(pointer) = arguments.first() else {
            self.error(span, "rydshift: a resolved `Pin` has no pinned type");
            return None;
        };
        let trait_witness = |trait_id: StdTrait| -> Option<SwiftType> {
            let Some(nested) = proof
                .nested
                .iter()
                .find(|nested| nested.trait_ref.trait_id == TraitId::Std(trait_id))
            else {
                self.error(
                    span,
                    "rydshift: a `Pin` impl without the proof of its bound",
                );
                return None;
            };
            self.witness_type(nested, span)
        };
        let deref = |ty: &Type| self.nested_witness(proof, StdTrait::Deref, ty, span);
        Some(match witnessed {
            Witnessed::Clone => self.nested_witness(proof, StdTrait::Clone, pointer, span)?,
            Witnessed::Copy => self.nested_witness(proof, StdTrait::Copy, pointer, span)?,
            Witnessed::Format(
                format @ (FmtTrait::Debug | FmtTrait::Display | FmtTrait::Pointer),
            ) => self.nested_witness(proof, StdTrait::Fmt(format), pointer, span)?,
            Witnessed::PartialEq | Witnessed::PartialOrd => {
                let Some(Type::Std(StdType::Pin, compared)) = proof.trait_ref.types().next() else {
                    self.error(
                        span,
                        "rydshift: a `Pin` comparison without its other pointer",
                    );
                    return None;
                };
                let Some(other) = compared.first() else {
                    self.error(span, "rydshift: a compared `Pin` without its pinned type");
                    return None;
                };
                let (runtime, trait_id) = if witnessed == Witnessed::PartialEq {
                    (Runtime::PinnedPartialEq, StdTrait::PartialEq)
                } else {
                    (Runtime::PinnedPartialOrd, StdTrait::PartialOrd)
                };
                runtime_type(
                    runtime,
                    vec![deref(pointer)?, deref(other)?, trait_witness(trait_id)?],
                )
            }
            Witnessed::Ord => runtime_type(
                Runtime::PinnedOrd,
                vec![deref(pointer)?, trait_witness(StdTrait::Ord)?],
            ),
            Witnessed::Hash => runtime_type(
                Runtime::PinnedHash,
                vec![deref(pointer)?, trait_witness(StdTrait::Hash)?],
            ),
            Witnessed::Format(_) | Witnessed::Hasher => {
                self.error(
                    span,
                    "rydshift: rustc selected a standard witness for a trait the type does not implement",
                );
                return None;
            }
        })
    }
}
