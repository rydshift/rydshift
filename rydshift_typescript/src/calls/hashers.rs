//! Hashers. Generic code holds a hasher as the runtime's, which writes as Rust's defaults do
//! except where its class overrides them, so a hasher of the crate's is wrapped in one that
//! forwards to the methods its impl writes wherever it is handed to code that hashes.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Call, Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::item::Impl;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::hasher::{BuildHasherMethod, HasherMethod};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::index::FunctionDeclaration;
use super::super::runtime::RuntimeValue;
use super::super::runtime::ordering::{TraitMethod, TraitRecordMember};
use super::super::runtime::records::HasherForwarding;
use super::records::members::runtime_bound;

/// The function of the runtime's `Hasher` namespace a method of `Hasher` is.
const fn hasher_function(method: HasherMethod) -> &'static str {
    match method {
        HasherMethod::Finish => "finish",
        HasherMethod::Write => "write",
        HasherMethod::WriteU8 => "writeU8",
        HasherMethod::WriteU16 => "writeU16",
        HasherMethod::WriteU32 => "writeU32",
        HasherMethod::WriteU64 => "writeU64",
        HasherMethod::WriteU128 => "writeU128",
        HasherMethod::WriteUsize => "writeUsize",
        HasherMethod::WriteI8 => "writeI8",
        HasherMethod::WriteI16 => "writeI16",
        HasherMethod::WriteI32 => "writeI32",
        HasherMethod::WriteI64 => "writeI64",
        HasherMethod::WriteI128 => "writeI128",
        HasherMethod::WriteIsize => "writeIsize",
        HasherMethod::WriteLengthPrefix => "writeLengthPrefix",
        HasherMethod::WriteStr => "writeStr",
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// A call of a method of `Hasher` on the hasher `proof` is of: the runtime's method of it.
    pub(super) fn hasher_call(
        &self,
        method: HasherMethod,
        proof: &Proof,
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        let mut values = self.operands(arguments).into_iter();
        let Some(hasher) = values
            .next()
            .and_then(|hasher| self.runtime_hasher(hasher, proof, span))
        else {
            return self.rejected(span, "rydshift: a call of `Hasher` without its hasher");
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Hasher, hasher_function(method)),
            std::iter::once(hasher).chain(values).collect::<Vec<_>>(),
        )
    }

    /// `hasher`, a borrow of the hasher `proof` proves `Hasher` for, as the runtime's: one of the
    /// crate's wrapped by the record of its impl, and the runtime's as it is, which is what
    /// generic code holds.
    pub(crate) fn runtime_hasher(
        &self,
        hasher: JsExpression<'a>,
        proof: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        match &proof.source {
            ProofSource::Local(_) => Some(self.js.call(
                self.runtime_member(
                    RuntimeValue::Hasher,
                    HasherForwarding::held(self.program.integers).as_str(),
                ),
                [hasher, self.trait_record(proof, span)?],
            )),
            // A borrow of a hasher is the hasher it borrows.
            ProofSource::Standard if matches!(proof.trait_ref.self_ty, Type::Reference { .. }) => {
                let borrowed = proof
                    .nested
                    .iter()
                    .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Hasher))?;
                self.runtime_hasher(hasher, borrowed, span)
            }
            ProofSource::Standard
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. } => Some(hasher),
            ProofSource::Builtin
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::OpaqueZip
            | ProofSource::HandedTypeIdentity(_) => {
                self.error(span, "rydshift: this hasher is not supported");
                None
            }
        }
    }

    /// `Hash::hash` through the record `proofs` begins with, into the hasher the call borrows,
    /// as the runtime's. The proof of its `Hasher` follows where the resolver hands one.
    pub(super) fn hash_call(
        &self,
        proofs: &[Proof],
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(record) = proofs
            .first()
            .and_then(|proof| self.trait_record(proof, span))
        else {
            return self.js.undefined();
        };
        let mut values = self.operands(arguments);
        if let (Some(hasher), Some(proof)) = (
            values.get_mut(1),
            proofs
                .get(1)
                .filter(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Hasher)),
        ) {
            let borrowed = std::mem::replace(hasher, self.js.undefined());
            match self.runtime_hasher(borrowed, proof, span) {
                Some(runtime) => *hasher = runtime,
                None => return self.js.undefined(),
            }
        }
        self.js
            .call(self.js.member(record, TraitMethod::Hash.as_str()), values)
    }

    /// The argument `value` of a call of the crate's `callee`, which declares the parameter
    /// `declared`: a hasher of the crate's handed as a hasher is the runtime's wrapper of it.
    pub(crate) fn hasher_argument(
        &self,
        value: JsExpression<'a>,
        declared: &Type,
        argument: &Expression,
        call: &Call,
        callee: &FunctionDeclaration<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        if !self.hasher_parameter(declared, callee.parent_generics, &callee.function.generics) {
            return value;
        }
        let handed = argument.ty.peel_references();
        let Some(proof) = call.proofs.iter().find(|proof| {
            proof.trait_ref.trait_id == TraitId::Std(StdTrait::Hasher)
                && proof.trait_ref.self_ty == *handed
        }) else {
            return value;
        };
        self.runtime_hasher(value, proof, span)
            .unwrap_or_else(|| self.js.undefined())
    }

    /// A hasher of the crate's is handed to `callee` as the runtime's wrapper of it, so the
    /// function may only hold it as a hasher: by itself or a borrow of it, bound by nothing
    /// else, and never given back.
    pub(crate) fn check_hasher_parameters(
        &self,
        call: &Call,
        callee: &FunctionDeclaration<'_>,
        span: SpanId,
    ) {
        let function = callee.function;
        let bounds: Vec<_> = callee
            .parent_generics
            .into_iter()
            .flat_map(|generics| &generics.bounds)
            .chain(&function.generics.bounds)
            .collect();
        let parameters: Vec<_> = callee
            .parent_generics
            .into_iter()
            .flat_map(|generics| &generics.params)
            .chain(&function.generics.params)
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .collect();
        for bound in &bounds {
            let Type::Parameter(parameter) = &bound.self_ty else {
                continue;
            };
            if bound.trait_id != TraitId::Std(StdTrait::Hasher) {
                continue;
            }
            let handed = parameters
                .iter()
                .position(|param| param.id == *parameter)
                .and_then(|position| call.type_arguments.get(position));
            let wrapped = call.proofs.iter().any(|proof| {
                proof.trait_ref.trait_id == TraitId::Std(StdTrait::Hasher)
                    && Some(&proof.trait_ref.self_ty) == handed
                    && wraps(proof)
            });
            if !wrapped {
                continue;
            }
            let mentions = |ty: &Type| {
                let mut found = Vec::new();
                ty.collect_parameters(&mut found);
                found.contains(parameter)
            };
            let bound_otherwise = bounds.iter().any(|other| {
                other.self_ty == bound.self_ty
                    && other.trait_id != TraitId::Std(StdTrait::Hasher)
                    && runtime_bound(other.trait_id)
            });
            let held_otherwise = mentions(&function.output)
                || function.parameter_types().iter().any(|ty| {
                    let held = match ty.as_ref() {
                        Type::Reference { pointee, .. } => pointee.as_ref(),
                        other => other,
                    };
                    held != &bound.self_ty && mentions(ty)
                });
            if bound_otherwise || held_otherwise {
                self.error(
                    span,
                    "rydshift: a hasher of the crate's is handed to generic code only as a hasher, borrowed or by itself, and never given back",
                );
            }
        }
    }
}

/// Whether the hasher `proof` proves `Hasher` for is one of the crate's, which the runtime
/// holds wrapped.
fn wraps(proof: &Proof) -> bool {
    match &proof.source {
        ProofSource::Local(_) => true,
        ProofSource::Standard => proof
            .nested
            .iter()
            .filter(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Hasher))
            .any(wraps),
        ProofSource::Builtin
        | ProofSource::EnclosingBound { .. }
        | ProofSource::AssociatedTypeBound { .. }
        | ProofSource::Vtable { .. }
        | ProofSource::TypeName(_)
        | ProofSource::HandedTypeName(_)
        | ProofSource::TypeIdentity(_)
        | ProofSource::OpaqueZip
        | ProofSource::HandedTypeIdentity(_) => false,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The `BuildHasher` of a `BuildHasherDefault<H>`, `bound`, whose nested proofs are `H`'s
    /// `Default` and `Hasher`: each hasher is `H::default()`, as the runtime's.
    pub(crate) fn build_hasher_default_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let nested = |trait_id: StdTrait| {
            bound
                .nested
                .iter()
                .find(|proof| proof.trait_ref.trait_id == TraitId::Std(trait_id))
        };
        let (Some(default), Some(hasher)) = (nested(StdTrait::Default), nested(StdTrait::Hasher))
        else {
            self.error(
                span,
                "rydshift: a `BuildHasherDefault` without the proofs of its hasher",
            );
            return None;
        };
        let made = self.js.call(
            self.js.member(
                self.trait_record(default, span)?,
                TraitMethod::Default.as_str(),
            ),
            [],
        );
        let runtime = self.runtime_hasher(made, hasher, span)?;
        Some(self.js.call(
            self.runtime_member(
                RuntimeValue::BuildHasherDefault,
                TraitRecordMember::BuildHasher.as_str(),
            ),
            [self.js.arrow_expr(Vec::new(), runtime)],
        ))
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The member `name` of the record of `implementation`, a crate's impl of `BuildHasher`,
    /// whose body is `call`: `build_hasher` gives the hasher it makes as the runtime's, which is
    /// what a map and generic code hash with. A `hash_one` of its own is rejected, since a map
    /// hashes as the trait's does.
    pub(crate) fn build_hasher_member(
        &self,
        implementation: &Impl,
        name: &str,
        call: JsExpression<'a>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        match BuildHasherMethod::parse(name) {
            Some(BuildHasherMethod::BuildHasher) => {
                let Some(proof) = implementation
                    .associated_types
                    .iter()
                    .flat_map(|associated| &associated.proofs)
                    .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Hasher))
                else {
                    self.error(
                        span,
                        "rydshift: a `BuildHasher` whose hasher has no proof of `Hasher`",
                    );
                    return None;
                };
                self.runtime_hasher(call, proof, span)
            }
            Some(BuildHasherMethod::HashOne) => {
                self.error(
                    span,
                    "rydshift: a `BuildHasher` that writes its own `hash_one` is not supported: a hash map hashes with the hasher `build_hasher` makes",
                );
                None
            }
            None => {
                self.error(span, "rydshift: a method `BuildHasher` does not declare");
                None
            }
        }
    }
}
