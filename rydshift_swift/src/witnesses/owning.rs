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

/// How generic code holds the closure a witness is of.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Held {
    /// As the runtime's `Owning`, which a closure crossing to it is made one of.
    Owning,
    /// As the closure itself.
    AsItself,
}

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
                "rydshift: a standard `ToString` witness has no nested `Display` proof",
            );
            return None;
        };
        Some(runtime_type(
            Runtime::Displayed,
            vec![self.witness_type(display, span)?],
        ))
    }

    /// The compiler's own `Clone` or `Copy`, `witnessed`, of the closure or function `ty`, which
    /// generic code holds as `held`: the runtime's `OwningClone` or `OwningCopy`, which makes one
    /// a clone copies what it holds of again from clones or copies of them, and an `Owning` that
    /// holds nothing a clone copies itself; and otherwise a copy, which holds nothing a clone
    /// copies.
    pub(crate) fn closure_clone_witness(
        &self,
        witnessed: Witnessed,
        ty: &Type,
        located: bool,
        held: Held,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Type::Function {
            params,
            output,
            cloning,
            caller,
            ..
        } = ty
        else {
            self.error(
                span,
                "rydshift: the `Clone` of a closure of a type that is no function's",
            );
            return None;
        };
        Some(match (cloning, held) {
            (Cloning::Remakes, Held::Owning | Held::AsItself) | (Cloning::Shares, Held::Owning) => {
                let mut parts = Vec::new();
                for param in params {
                    parts.push(self.swift_type(param, Some(span))?);
                }
                if located || caller.tracks() {
                    parts.push(Runtime::Location.ty(Vec::new()));
                    parts.push(Runtime::Location.ty(Vec::new()));
                }
                parts.push(self.swift_type(output, Some(span))?);
                let remade = if witnessed == Witnessed::Copy {
                    Runtime::OwningCopy
                } else {
                    Runtime::OwningClone
                };
                runtime_type(remade, parts)
            }
            (Cloning::Shares, Held::AsItself) => {
                runtime_type(Runtime::Copied, vec![self.swift_type(ty, Some(span))?])
            }
        })
    }
}
