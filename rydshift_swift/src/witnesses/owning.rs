//! The witnesses of the standard library's impls of the traits that make an owned value of a
//! borrowed one: `ToString`, which writes the value through its `Display`, and `ToOwned`; and
//! the compiler's own `Clone` and `Copy` of a closure, which make one that owns what it holds
//! again.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Cloning, Type};

use super::{Witnessed, runtime_type};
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
            self.error(
                span,
                "rydshift: the standard library's `ToString` proof without its `Display` proof",
            );
            return None;
        };
        Some(runtime_type(
            Runtime::Displayed,
            vec![self.witness_type(display, span)?],
        ))
    }

    /// The witness of the standard library's `ToOwned` that `proof` selects: a `str`'s makes a
    /// `String`, and any other's is the runtime's of its `Clone`. A call of the witness is handed
    /// the drop of the owned value, which a slice uses for clones made before a later one panics.
    pub(super) fn witness_to_owned(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let held = &proof.trait_ref.self_ty;
        if *held == Type::Str {
            return Some(runtime_type(Runtime::Str, Vec::new()).member("ToOwned", Vec::new()));
        }
        self.owned_witness(proof, span)
    }

    /// The compiler's own `Clone` or `Copy`, `witnessed`, of the closure or function `ty`: the
    /// runtime's `OwningClone` or `OwningCopy`, which makes one a clone copies what it holds of
    /// again from clones or copies of them, and otherwise a copy, which holds nothing a clone
    /// copies.
    pub(super) fn closure_clone_witness(
        &self,
        witnessed: Witnessed,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Type::Function {
            params,
            output,
            cloning,
            ..
        } = ty
        else {
            self.error(
                span,
                "rydshift: the `Clone` of a closure of a type that is no function's",
            );
            return None;
        };
        Some(match cloning {
            Cloning::Remakes => {
                let mut parts = Vec::new();
                for param in params {
                    parts.push(self.swift_type(param, Some(span))?);
                }
                parts.push(self.swift_type(output, Some(span))?);
                let remade = if witnessed == Witnessed::Copy {
                    Runtime::OwningCopy
                } else {
                    Runtime::OwningClone
                };
                runtime_type(remade, parts)
            }
            Cloning::Shares => {
                runtime_type(Runtime::Copied, vec![self.swift_type(ty, Some(span))?])
            }
        })
    }
}
