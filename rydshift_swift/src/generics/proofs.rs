//! The witness metatypes a generic call is handed for its proof-bearing bounds.

use rydshift_ir::call::{Call, Proof, TraitId};
use rydshift_ir::generics::{GenericParamId, TraitRef};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::callables::{asserted_function, callable};
use super::crossed::Instantiation;
use super::programs::ProgramCallable;
use crate::SwiftCodegen;
use crate::runtime::{LendingName, Runtime};
use crate::swift::{Expression, Type as SwiftType};
use crate::witnesses::Witnessed;
use crate::witnesses::owning::Held;

/// How a callee takes the type a bound of its bounds: whether as a function, by a bound of it by a
/// trait a closure meets, whether it takes any type so, those it holds as the runtime's `Owning`,
/// and the values of the program's the call hands it as functions.
pub(crate) struct Taken<'taken> {
    pub(crate) located: bool,
    pub(crate) callables: bool,
    pub(crate) owning: &'taken [GenericParamId],
    pub(crate) programs: &'taken [ProgramCallable],
    /// What the call instantiates the callee at, where it is known: a parameter the callee takes
    /// as a function is the callable the callee holds.
    pub(crate) instantiation: Option<&'taken Instantiation>,
}

impl SwiftCodegen<'_> {
    /// The witnesses a call of a function with `bounds` passes, from the call's proofs; the
    /// callee holds each of `owning` as the runtime's `Owning`.
    pub(crate) fn call_witnesses<'bound>(
        &self,
        bounds: impl Iterator<Item = &'bound TraitRef>,
        owning: &[GenericParamId],
        call: &Call,
        (programs, instantiation): (&[ProgramCallable], &Instantiation),
        span: SpanId,
    ) -> Option<Vec<Expression>> {
        self.witnesses_instantiated(
            bounds,
            &[],
            owning,
            (&call.proofs, programs),
            Some(instantiation),
            span,
        )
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
        self.proof_witnesses_within(bounds, &[], owning, proofs, programs, span)
    }

    /// The same, of a method whose trait's bounds `context` are: a parameter of the trait one of
    /// them takes as a function is one, though only the method's own bounds take a proof.
    pub(crate) fn proof_witnesses_within<'bound>(
        &self,
        bounds: impl Iterator<Item = &'bound TraitRef>,
        context: &[&TraitRef],
        owning: &[GenericParamId],
        proofs: &[Proof],
        programs: &[ProgramCallable],
        span: SpanId,
    ) -> Option<Vec<Expression>> {
        self.witnesses_instantiated(bounds, context, owning, (proofs, programs), None, span)
    }

    /// The same, where the call's instantiation of the callee may be known.
    fn witnesses_instantiated<'bound>(
        &self,
        bounds: impl Iterator<Item = &'bound TraitRef>,
        context: &[&TraitRef],
        owning: &[GenericParamId],
        (proofs, programs): (&[Proof], &[ProgramCallable]),
        instantiation: Option<&Instantiation>,
        span: SpanId,
    ) -> Option<Vec<Expression>> {
        let own_bounds: Vec<&TraitRef> = bounds.collect();
        let all_bounds: Vec<&TraitRef> = own_bounds.iter().chain(context).copied().collect();
        let proof_bounds: Vec<&TraitRef> = own_bounds
            .iter()
            .copied()
            .filter(|bound| self.proof_bearing(bound))
            .collect();
        // A call on a trait object holds, after these, the proofs of its trait's function-trait
        // bounds, which no bound of the method's takes.
        if proofs.len() < proof_bounds.len() {
            self.error(
                span,
                "rydshift: a call with other than a proof of each of its bounds",
            );
            return None;
        }
        let callables = all_bounds
            .iter()
            .any(|candidate| callable(candidate.trait_id));
        let mut handed = Vec::new();
        let mut witnesses = Vec::new();
        for (bound, proof) in proof_bounds.into_iter().zip(proofs) {
            if !self.witnessed(bound) {
                continue;
            }
            let located = matches!(&bound.self_ty, Type::Parameter(param)
            if all_bounds.iter().any(|candidate| {
                candidate.self_ty == Type::Parameter(param.clone())
                    && callable(candidate.trait_id)
            }));
            let taken = Taken {
                located,
                callables,
                owning,
                programs,
                instantiation,
            };
            witnesses.push(self.proof_witness(bound, proof, &taken, span)?);
            handed.push((bound, proof));
        }
        let witnesses = self.cow_formed_witnesses(&handed, witnesses, span)?;
        Some(
            self.tied_witnesses(&handed, witnesses, span)?
                .into_iter()
                .map(Expression::Metatype)
                .collect(),
        )
    }

    /// The witness a call hands for `bound`, a bound of its callee's, by `proof`, as `taken` says
    /// the callee takes the type it bounds.
    pub(crate) fn proof_witness(
        &self,
        bound: &TraitRef,
        proof: &Proof,
        taken: &Taken<'_>,
        span: SpanId,
    ) -> Option<SwiftType> {
        // A shared borrow of a closure is called as the closure, and copied as it is.
        let callable = match &proof.trait_ref.self_ty {
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(**pointee, Type::Function { .. }) => pointee,
            held => held,
        };
        let callable_clone = Witnessed::of(proof.trait_ref.trait_id).filter(|kind| {
            matches!(kind, Witnessed::Clone | Witnessed::Copy)
                && matches!(callable, Type::Function { .. })
        });
        let asserted_callable = taken
            .callables
            .then(|| asserted_function(&proof.trait_ref.self_ty))
            .flatten();
        let asserted_wrapper = match proof.trait_ref.trait_id {
            TraitId::Std(StdTrait::Deref) => Some(Runtime::AssertUnwindSafeFunctionDeref),
            TraitId::Std(StdTrait::DerefMut) => Some(Runtime::AssertUnwindSafeFunctionDerefMut),
            TraitId::Std(_) | TraitId::User(_) => None,
        };
        let pointer_identity = match proof.trait_ref.trait_id {
            TraitId::Std(StdTrait::Deref) => Some(Runtime::Itself),
            TraitId::Std(StdTrait::DerefMut) => Some(Runtime::Lending(LendingName::Held)),
            TraitId::Std(_) | TraitId::User(_) => None,
        };
        let program = if let Type::Parameter(param) = &bound.self_ty {
            taken.programs.iter().find(|program| {
                program.param == *param && program.program == proof.trait_ref.self_ty
            })
        } else {
            None
        };
        if let Some(program) = program {
            self.program_witness(program, proof, span)
        } else if let (Some(signature), Some(wrapper)) = (asserted_callable, asserted_wrapper) {
            self.callable_wrapper_type(wrapper, &signature.located(), Some(span))
        } else if taken.located
            && let Some(identity) = pointer_identity
            && matches!(
                proof.trait_ref.self_ty,
                Type::Reference { .. } | Type::Std(StdType::Box, _)
            )
            && let Some(held) = self.held_callable(bound, proof, taken, span)
        {
            // A box or a borrow of a callable is the callable generic code holds, which it
            // points to.
            Some(identity.ty(vec![held?]))
        } else if taken.located
            && let Some(kind) = callable_clone
        {
            let held = if matches!(&bound.self_ty, Type::Parameter(param) if taken.owning.contains(param))
            {
                Held::Owning
            } else {
                Held::AsItself
            };
            self.closure_clone_witness(kind, callable, true, held, span)
        } else {
            self.witness_type(proof, span)
        }
    }

    /// The callable generic code holds of the box or borrow `proof` is of, as the callee of
    /// `bound` holds it: as the call instantiates it where that is known, otherwise as the
    /// callable's own signature says. `None` where it is of no callable.
    fn held_callable(
        &self,
        bound: &TraitRef,
        proof: &Proof,
        taken: &Taken<'_>,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        if let (Type::Parameter(param), Some(instantiation)) = (&bound.self_ty, taken.instantiation)
            && instantiation
                .erased
                .iter()
                .any(|erased| erased.param == *param)
        {
            return Some(self.callee_type(&bound.self_ty, instantiation, span));
        }
        let signature = self.signature(&proof.trait_ref.self_ty)?;
        let owning =
            matches!(&bound.self_ty, Type::Parameter(param) if taken.owning.contains(param));
        Some(self.located_callable_type(signature, owning, span))
    }
}
