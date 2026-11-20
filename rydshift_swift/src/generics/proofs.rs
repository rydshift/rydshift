//! The witness metatypes a generic call is handed for its proof-bearing bounds.

use rydshift_ir::call::{Call, Proof};
use rydshift_ir::generics::{GenericParamId, TraitRef};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::callables::callable;
use super::programs::ProgramCallable;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Expression;
use crate::witnesses::Witnessed;
use crate::witnesses::owning::Held;

impl SwiftCodegen<'_> {
    /// The witnesses a call of a function with `bounds` passes, from the call's proofs; the
    /// callee holds each of `owning` as the runtime's `Owning`.
    pub(crate) fn call_witnesses<'bound>(
        &self,
        bounds: impl Iterator<Item = &'bound TraitRef>,
        owning: &[GenericParamId],
        call: &Call,
        programs: &[ProgramCallable],
        span: SpanId,
    ) -> Option<Vec<Expression>> {
        self.proof_witnesses(bounds, owning, &call.proofs, programs, span)
    }

    /// The witness of each of `bounds` a call hands on, by `proofs`, one of each bound; the
    /// callee holds each of `owning` as the runtime's `Owning`, which a closure crosses to, and a
    /// value of the program's of `programs` as the `Owning` of it, whose other traits are its own.
    pub(crate) fn proof_witnesses<'bound>(
        &self,
        bounds: impl Iterator<Item = &'bound TraitRef>,
        owning: &[GenericParamId],
        proofs: &[Proof],
        programs: &[ProgramCallable],
        span: SpanId,
    ) -> Option<Vec<Expression>> {
        let all_bounds: Vec<&TraitRef> = bounds.collect();
        let proof_bounds: Vec<&TraitRef> = all_bounds
            .iter()
            .copied()
            .filter(|bound| self.proof_bearing(bound))
            .collect();
        if proof_bounds.len() != proofs.len() {
            self.error(
                span,
                "rydshift: a call with other than a proof of each of its bounds",
            );
            return None;
        }
        let mut witnesses = Vec::new();
        for (bound, proof) in proof_bounds.into_iter().zip(proofs) {
            if !self.witnessed(bound) {
                continue;
            }
            let located_callable = matches!(&bound.self_ty, Type::Parameter(param)
            if all_bounds.iter().any(|candidate| {
                candidate.self_ty == Type::Parameter(param.clone())
                    && callable(candidate.trait_id)
            }));
            let callable_clone = Witnessed::of(proof.trait_ref.trait_id).filter(|kind| {
                matches!(kind, Witnessed::Clone | Witnessed::Copy)
                    && matches!(proof.trait_ref.self_ty, Type::Function { .. })
            });
            let asserted_callable = if all_bounds
                .iter()
                .any(|candidate| callable(candidate.trait_id))
                && let Type::Std(StdType::AssertUnwindSafe, arguments) = &proof.trait_ref.self_ty
                && let Some(function @ Type::Function { .. }) = arguments.first()
            {
                Some(function)
            } else {
                None
            };
            let asserted_wrapper = match proof.trait_ref.trait_id {
                rydshift_ir::call::TraitId::Std(StdTrait::Deref) => {
                    Some(Runtime::AssertUnwindSafeFunctionDeref)
                }
                rydshift_ir::call::TraitId::Std(StdTrait::DerefMut) => {
                    Some(Runtime::AssertUnwindSafeFunctionDerefMut)
                }
                rydshift_ir::call::TraitId::Std(_) | rydshift_ir::call::TraitId::User(_) => None,
            };
            let program = if let Type::Parameter(param) = &bound.self_ty {
                programs.iter().find(|program| {
                    program.param == *param && program.program == proof.trait_ref.self_ty
                })
            } else {
                None
            };
            let witness = if let Some(program) = program {
                self.program_witness(program, proof, span)?
            } else if let (Some(function), Some(wrapper)) = (asserted_callable, asserted_wrapper) {
                self.located_callable_wrapper_type(wrapper, function, Some(span))?
            } else if located_callable && let Some(kind) = callable_clone {
                let held = match &bound.self_ty {
                    Type::Parameter(param) if owning.contains(param) => Held::Owning,
                    _ => Held::AsItself,
                };
                self.closure_clone_witness(kind, &proof.trait_ref.self_ty, true, held, span)?
            } else {
                self.witness_type(proof, span)?
            };
            witnesses.push(Expression::Metatype(witness));
        }
        Some(witnesses)
    }
}
