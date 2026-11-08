//! The binding that makes an adapter of a value whose impl of a trait conforms to the protocol the
//! trait stands for, and the check on calls of a protocol's requirements.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgs, GenericArgsRef, Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::host::swift::{
    Completion, Conversion, Isolation, Operand, SwiftCall, SwiftHostType, SwiftOperation,
};
use rydshift_ir::host::{HostCall, HostPlatform};
use rydshift_ir::item::Param;

use crate::resolve::body::BodyResolver;
use crate::resolve::calls::{CallOperands, CallSite};
use crate::resolve::host::attribute::Adapting;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The body of the adapter's binding `def_id`: its call over `params`, for where the binding
    /// is a value rather than called.
    pub(in crate::resolve) fn adapting_body(
        &mut self,
        def_id: DefId,
        adapting: Adapting,
        params: &[Param],
    ) -> Expression {
        let tcx = self.resolver.tcx;
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def_id)
                .instantiate_identity()
                .skip_normalization(),
        );
        let inputs = signature.inputs().to_vec();
        let site = CallSite {
            span: tcx.def_span(def_id),
            fn_span: tcx.def_span(def_id),
            output: signature.output(),
            operands: inputs.clone(),
            underlying: inputs,
            thir: None,
        };
        let operands = params
            .iter()
            .map(|param| Expression {
                kind: ExpressionKind::Local(param.local),
                ty: param.ty.clone(),
                span: param.span,
            })
            .collect();
        self.adapting_call(
            &site,
            def_id,
            GenericArgs::identity_for_item(tcx, def_id),
            adapting,
            CallOperands::Resolved(operands),
        )
    }

    /// The call of the adapter's binding `def_id` made at `site`, handed the proof of its type
    /// parameter's bound, which selects the impl the adapter calls.
    pub(in crate::resolve) fn adapting_call(
        &mut self,
        site: &CallSite<'tcx>,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        adapting: Adapting,
        operands: CallOperands<'_>,
    ) -> Expression {
        let span = site.span;
        if !self.resolver.reaches(HostPlatform::Apple, def_id, span) {
            return self.unsupported_value(site);
        }
        let tcx = self.resolver.tcx;
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def_id)
                .instantiate(tcx, generic_args)
                .skip_normalization(),
        );
        let Some(call) = self.adapt(
            def_id,
            adapting,
            signature.inputs(),
            signature.output(),
            span,
        ) else {
            return self.unsupported_value(site);
        };
        Expression {
            kind: ExpressionKind::Call {
                call: Call {
                    item: CallItem::Host(Box::new(HostCall::Swift(call))),
                    type_arguments: generic_args.types().map(|ty| self.ty(ty, span)).collect(),
                    selected_self_ty: None,
                    const_arguments: Vec::new(),
                    proofs: self.call_proofs(def_id, generic_args, span),
                    layouts: None,
                    // A value the platform cannot hold panics where the binding is called.
                    caller: Some(self.caller(site.fn_span)),
                    site: Some(self.caller(site.fn_span)),
                },
                arguments: self.resolved_operands(operands),
            },
            ty: self.ty(site.output, span),
            span: self.resolver.span(span),
        }
    }

    /// The call an adapter's binding `def_id` makes over values of `inputs`, giving `output`: the
    /// proof that it runs on the main thread, then the value the adapter holds, of the binding's
    /// type parameter, whose bound is the trait that stands for the protocol it gives.
    fn adapt(
        &self,
        def_id: DefId,
        adapting: Adapting,
        inputs: &[Ty<'tcx>],
        output: Ty<'tcx>,
        span: Span,
    ) -> Option<SwiftCall> {
        let resolver = self.resolver;
        let tcx = resolver.tcx;
        let declared = tcx
            .instantiate_bound_regions_with_erased(
                tcx.fn_sig(def_id)
                    .instantiate_identity()
                    .skip_normalization(),
            )
            .inputs()
            .to_vec();
        let adapted = declared.iter().find_map(|input| match input.kind() {
            TyKind::Param(param) => Some(*param),
            _ => None,
        });
        // The protocol of the trait that bounds the value's type.
        let protocol = adapted.and_then(|param| {
            tcx.param_env(def_id)
                .caller_bounds()
                .filter_map(|clause| clause.as_trait_clause())
                .map(|clause| tcx.instantiate_bound_regions_with_erased(clause))
                .filter(|clause| {
                    matches!(clause.self_ty().kind(), TyKind::Param(bounded) if *bounded == param)
                })
                .find_map(|clause| resolver.adapter_of(clause.def_id()))
        });
        let Some(protocol) = protocol else {
            resolver.error(
                span,
                "rydshift: an adapter is of a value whose type's bound is a trait that stands for a protocol of Swift's",
            );
            return None;
        };
        let mut operands = Vec::new();
        let mut on_main_thread = false;
        for (input, declared) in inputs.iter().zip(&declared) {
            match (resolver.apple_type_of(*input), declared.kind()) {
                (Some(SwiftHostType::MainThread), _) => {
                    on_main_thread = true;
                    operands.push(Operand::Token);
                }
                (_, TyKind::Param(_)) => operands.push(Operand::Conformer),
                _ => return self.unfitting_adapter(span),
            }
        }
        let gives = matches!(
            resolver.apple_type_of(output),
            Some(SwiftHostType::Existential { path, .. }) if path == protocol
        );
        if !gives
            || operands
                .iter()
                .filter(|operand| matches!(operand, Operand::Conformer))
                .count()
                != 1
        {
            return self.unfitting_adapter(span);
        }
        // An adapter is an object of the main actor's, which only the main thread makes.
        if !on_main_thread {
            resolver.error(
                span,
                format!(
                    "rydshift: `{}` runs on the main actor, and takes `MainThread`",
                    tcx.def_path_str(def_id)
                ),
            );
            return None;
        }
        Some(SwiftCall {
            operation: SwiftOperation::Adapt(protocol),
            operands,
            output: Conversion::Same,
            isolation: Isolation::MainActor,
            availability: adapting.availability,
            module: adapting.module,
            completion: Completion::Returned,
        })
    }

    fn unfitting_adapter<T>(&self, span: Span) -> Option<T> {
        self.resolver.error(
            span,
            "rydshift: an adapter's binding takes `MainThread` and a value of its type parameter, and gives the protocol's `any`",
        );
        None
    }

    /// Whether a call of `def_id`, a method of a trait, may be made: a requirement of a protocol
    /// of Swift's is called only on a type whose impl writes it, since one an impl leaves out is
    /// the platform's alone. Reported at `span` where it may not.
    pub(in crate::resolve) fn requirement_reached(
        &self,
        def_id: DefId,
        target: Option<DefId>,
        span: Span,
    ) -> bool {
        let tcx = self.resolver.tcx;
        let Some(trait_def) = tcx.trait_of_assoc(def_id) else {
            return true;
        };
        if self.resolver.conformance_of(trait_def).is_none()
            || target.is_some_and(|target| tcx.impl_of_assoc(target).is_some())
        {
            return true;
        }
        self.resolver.error(
            span,
            format!(
                "rydshift: `{}` is a requirement of a protocol of Swift's, called where no impl that writes it is known: one an impl leaves out is the platform's alone",
                tcx.def_path_str(def_id)
            ),
        );
        false
    }
}
