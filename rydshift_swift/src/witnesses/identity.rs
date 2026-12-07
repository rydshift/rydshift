//! The witnesses of the standard library's impls of `Any`, a type's identity, and of `Error`.

use rydshift_ir::call::{Proof, TraitId, TypeIdentity};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::runtime_type;
use crate::SwiftCodegen;
use crate::items::objects::errors::sourceless;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The witness of the standard library's `Any` of `held`, a type the program names, whose
    /// `identity` a caseless enum of the module gives. The runtime names the identities of the
    /// types it makes a panic's payload of, `&'static str` and `String`.
    pub(super) fn any_witness(
        &self,
        held: &Type,
        identity: TypeIdentity,
        span: SpanId,
    ) -> Option<SwiftType> {
        let named = if matches!(
            held,
            Type::Reference { mutable: false, pointee } if **pointee == Type::Str
        ) {
            Runtime::StaticStrIdentity.ty(Vec::new())
        } else if matches!(held, Type::Std(StdType::String, arguments) if arguments.is_empty()) {
            Runtime::StringIdentity.ty(Vec::new())
        } else {
            self.type_identity_witness(identity)
        };
        Some(runtime_type(
            Runtime::Identified,
            vec![self.swift_type(held, Some(span))?, named],
        ))
    }

    /// The witness of the standard library's `Error` that `proof` selects: a shared reference's,
    /// which forwards to the impl of what it refers to, or an error of the standard library's with no
    /// `source`, by the impls of its supertraits.
    pub(super) fn error_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let held = &proof.trait_ref.self_ty;
        if let Type::Reference { mutable: false, .. } = held {
            let Some(referred) = proof
                .nested
                .iter()
                .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Error))
            else {
                self.error(
                    span,
                    "rydshift: the standard Error impl of a shared reference lacks its referred Error proof",
                );
                return None;
            };
            return Some(runtime_type(
                Runtime::SharedError,
                vec![self.witness_type(referred, span)?],
            ));
        }
        if let Type::Std(StdType::Box | StdType::Rc, _) = held {
            return self.pointer_error_witness(proof, span);
        }
        if matches!(held, Type::Std(StdType::IoError, _)) {
            return Some(Runtime::IoError.ty(Vec::new()).member("Error", Vec::new()));
        }
        // Its cause keeps the layout of the `PoisonError` it is, which the proof carries.
        if matches!(held, Type::Std(StdType::TryLockError, _)) {
            let Some(site) = proof.layouts else {
                self.error(
                    span,
                    "rydshift: an impl of `Error` of a `TryLockError` without the layout of its cause",
                );
                return None;
            };
            return Some(
                self.swift_type(held, Some(span))?
                    .member("Error", vec![self.handed_layout_kind(site, span)?]),
            );
        }
        if !sourceless(held) {
            self.error(
                span,
                "rydshift: a standard Error proof names none of the standard error representations",
            );
            return None;
        }
        let supertrait = |format: FmtTrait| {
            proof.supertraits.iter().find(|supertrait| {
                supertrait.trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(format))
            })
        };
        let (Some(debug), Some(display)) =
            (supertrait(FmtTrait::Debug), supertrait(FmtTrait::Display))
        else {
            self.error(
                span,
                "rydshift: an impl of `Error` without the proofs of its supertraits",
            );
            return None;
        };
        Some(runtime_type(
            Runtime::Sourceless,
            vec![
                self.witness_type(debug, span)?,
                self.witness_type(display, span)?,
            ],
        ))
    }
}
