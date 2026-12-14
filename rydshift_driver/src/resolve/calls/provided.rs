//! A call through a bound of a provided method of an iterator trait, which hands an impl of the
//! program's that writes its own of the method what the trait declares the method to take.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, TraitRef as RustTraitRef, TypeFlags, TypeVisitableExt};
use rustc_span::Span;
use rydshift_ir::call::{MethodArguments, ProofSource, ProvidedCall};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};

use crate::resolve::body::BodyResolver;
use crate::resolve::layouts::DemandKind;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// What a call of `def_id` at `generic_args` with `operands` hands an impl's own of it, where
    /// it is a provided method of an iterator trait whose `Self` only a bound knows: a receiver of a known type
    /// reaches the impl it has, which the call names itself.
    pub(super) fn provided_call(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        operands: &[Expression],
        span: Span,
    ) -> Option<Box<ProvidedCall>> {
        let method = self.resolver.provided_method(def_id)?;
        let receiver = generic_args.types().next()?;
        // An opaque type is its hidden type's, whose impl the call reaches by name.
        if !receiver.has_param() && !receiver.has_type_flags(TypeFlags::HAS_TY_PROJECTION) {
            return None;
        }
        let trait_def = self.resolver.tcx.trait_of_assoc(def_id)?;
        // What the trait declares the method to take and give, of its own parameters.
        let signature = self.resolver.tcx.instantiate_bound_regions_with_erased(
            self.resolver
                .tcx
                .fn_sig(def_id)
                .instantiate_identity()
                .skip_normalization(),
        );
        let receiver = self.selected_proof(
            RustTraitRef::from_assoc(self.resolver.tcx, trait_def, generic_args),
            span,
        );
        // Only a bound's impl is one the call cannot name.
        if !matches!(
            receiver.source,
            ProofSource::EnclosingBound { .. } | ProofSource::AssociatedTypeBound { .. }
        ) {
            return None;
        }
        let arguments = MethodArguments {
            type_arguments: generic_args.types().map(|ty| self.ty(ty, span)).collect(),
            const_arguments: self
                .resolver
                .own_const_arguments(def_id, generic_args, span),
            proofs: self.provided_proofs(def_id, generic_args, span),
            // What the method's own type parameters build, which the impl that meets it may sort
            // by.
            layouts: Some(self.resolver.layout_site(
                self.owner,
                span,
                DemandKind::Requirement {
                    method: def_id,
                    arguments: generic_args,
                },
            )),
        };
        // The method's declaration names its own parameters, which only its own bounds say
        // anything of: it is resolved as the method, not as the body that calls it.
        let _declaration = self.resolver.declaring(def_id);
        Some(Box::new(ProvidedCall {
            method,
            receiver,
            arguments,
            declared: self.resolver.generics(def_id),
            params: signature
                .inputs()
                .iter()
                .map(|input| self.ty(*input, span))
                .collect(),
            output: self.ty(signature.output(), span),
            links: self.resolver.provided_links(method),
            operands: operands.iter().map(uncoerced).collect(),
        }))
    }
}

/// `argument` as the method takes it: what the standard library's function is handed an iterator
/// or a range view of is handed to an impl's own as it is.
fn uncoerced(argument: &Expression) -> Expression {
    match &argument.kind {
        ExpressionKind::Coerce {
            kind: CoercionKind::IntoIterator { .. } | CoercionKind::RangeBounds { .. },
            operand,
        } => (**operand).clone(),
        _ => argument.clone(),
    }
}
