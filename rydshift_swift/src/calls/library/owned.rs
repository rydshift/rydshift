//! What a `Cow`'s methods are handed: the `ToOwned` of what it borrows, by the runtime's
//! witness of the standard impl, and the drop of what owns one.

use rydshift_ir::call::{Call, Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::proved;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::{CText, Runtime};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

impl<'ir> Lowering<'ir, '_> {
    /// The `Cow` a method of it is called on, its first argument, and the type that owns what it
    /// borrows.
    pub(super) fn cow_parts(
        &self,
        arguments: &'ir [Expression],
        span: SpanId,
    ) -> Option<(&'ir Type, &'ir Type)> {
        match arguments.first().map(|cow| cow.ty.peel_references()) {
            Some(cow @ Type::Std(StdType::Cow, parts)) => {
                let Some(owned) = parts.get(1) else {
                    self.module.error(
                        span,
                        "rydshift: a `Cow` without the type that owns what it borrows",
                    );
                    return None;
                };
                Some((cow, owned))
            }
            Some(_) | None => {
                self.module
                    .error(span, "rydshift: a method of `Cow` called on no `Cow`");
                None
            }
        }
    }

    /// What a method of `Cow` is handed after the `Cow`: the `ToOwned` of what it borrows, which
    /// its call proves, and the drop of `owned`, what owns one, where that has glue.
    pub(super) fn owning_handed(
        &self,
        call: &Call,
        owned: &Type,
        span: SpanId,
    ) -> Option<Vec<SwiftExpression>> {
        let Some(proof) = proved(call, StdTrait::ToOwned) else {
            self.module.error(
                span,
                "rydshift: a method of `Cow` without the `ToOwned` it owns by",
            );
            return None;
        };
        let mut handed = vec![SwiftExpression::Metatype(self.module.cow_owning(
            &proof.trait_ref.self_ty,
            proof,
            span,
        )?)];
        handed.extend(self.glue_drop(owned, span)?);
        Some(handed)
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// `Deref::deref` of a `Cow`: what it borrows, or the borrow of what it owns, by the
    /// `ToOwned` of what it borrows, which its impl's proof is handed.
    pub(in crate::calls) fn cow_deref(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        self.cow_parts(arguments, span)?;
        let owning = proved(call, StdTrait::ToOwned).or_else(|| {
            call.proofs.iter().find_map(|proof| {
                proof
                    .nested
                    .iter()
                    .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::ToOwned))
            })
        });
        let Some(owning) = owning else {
            self.module.error(
                span,
                "rydshift: a method of `Cow` without the `ToOwned` it owns by",
            );
            return None;
        };
        let cow = self.one(arguments, span, out)?;
        self.module.cow_value(cow, owning, span)
    }
}

impl SwiftCodegen<'_> {
    /// What `cow` borrows, or the borrow of what it owns, by `owning`, the proof of the `ToOwned` of
    /// what it borrows: the value, where its borrow keeps the place of one.
    pub(crate) fn cow_value(
        &self,
        cow: SwiftExpression,
        owning: &Proof,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let borrowed = &owning.trait_ref.self_ty;
        let witness = self.cow_owning(borrowed, owning, span)?;
        let lent = cow
            .member("deref")
            .call(vec![SwiftExpression::Metatype(witness)])
            .tried();
        let held = self.held_reference(&Type::Reference {
            mutable: false,
            pointee: Ty::new(borrowed.clone()),
        });
        Some(match borrowed {
            Type::Slice(_) if held => lent.member("shared"),
            _ if held => lent.member("value"),
            _ => lent,
        })
    }

    /// The runtime's witness of `proof`, an impl of `ToOwned`: a crate impl's own witness, a `str`'s,
    /// which makes a `String`, or a standard one's by the `Clone` it is bound by, with a slice making
    /// a vector of its elements' clones and any other's a clone.
    pub(crate) fn owned_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        // A bound generic code is handed is the witness it is handed.
        if !matches!(proof.source, ProofSource::Standard) {
            return self.witness_type(proof, span);
        }
        // Where the crate reads where text lies, the string is a copy in storage of its own.
        if proof.trait_ref.self_ty == Type::Str {
            let owning = if self.places_viewed_text() {
                "PlacedToOwned"
            } else {
                "ToOwned"
            };
            return Some(Runtime::Str.ty(Vec::new()).member(owning, Vec::new()));
        }
        // Operating-system text and a path own a copy of their bytes.
        if matches!(&proof.trait_ref.self_ty, Type::Std(StdType::Path(path), _) if path.is_text()) {
            return Some(Runtime::OsStrs.ty(Vec::new()).member("ToOwned", Vec::new()));
        }
        // A `CStr` owns a `CString` of a copy of its bytes.
        if matches!(
            &proof.trait_ref.self_ty,
            Type::Std(StdType::CStr(CStrType::CStr), _)
        ) {
            return Some(CText::CStrs.ty(Vec::new()).member("ToOwned", Vec::new()));
        }
        let Some(clone) = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Clone))
        else {
            // Every impl of `ToOwned` but `str`'s owns by a `Clone`, which its proof carries.
            self.error(
                span,
                "rydshift: an impl of `ToOwned` without the `Clone` it owns by",
            );
            return None;
        };
        let cloning = self.witness_type(clone, span)?;
        Some(if let Type::Slice(element) = &proof.trait_ref.self_ty {
            // Elements that are `TrivialClone` are copied into a vector, as the library's specialization
            // of `clone_into` does.
            let owning = if self.trivially_clone(element) {
                Runtime::OwnedCopies
            } else {
                Runtime::OwnedSlice
            };
            owning.ty(vec![
                self.swift_type(element, Some(span))?,
                cloning,
                self.table_items_kind(proof, span)?,
            ])
        } else {
            Runtime::OwnedClone.ty(vec![cloning])
        })
    }
}
