//! The body of an adapted function whose body a macro writes: a call of the function its adapter
//! writes beside it, which calls the island function (`adapters/runtime.rs`).

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArg, GenericArgs, GenericParamDefKind};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::item::Param;

use super::site::{CallOperands, CallSite};
use crate::resolve::body::BodyResolver;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The call of `runtime`, the function `def_id`'s adapter has the program call in its body's
    /// place, of its parameters `params`. It is generic over the same types and constants, in
    /// their order, and over lifetimes no call names.
    pub(in crate::resolve) fn runtime_body(
        &mut self,
        def_id: DefId,
        runtime: DefId,
        params: &[Param],
    ) -> Option<Expression> {
        let tcx = self.resolver.tcx;
        let span = tcx.def_span(def_id);
        let identity = GenericArgs::identity_for_item(tcx, def_id);
        let mut types = identity
            .iter()
            .filter(|argument| argument.as_type().is_some());
        let mut constants = identity
            .iter()
            .filter(|argument| argument.as_const().is_some());
        let arguments: Vec<GenericArg<'tcx>> = tcx
            .generics_of(runtime)
            .own_params
            .iter()
            .map(|parameter| match parameter.kind {
                GenericParamDefKind::Lifetime => Some(tcx.lifetimes.re_erased.into()),
                GenericParamDefKind::Type { .. } => types.next(),
                GenericParamDefKind::Const { .. } => constants.next(),
            })
            .collect::<Option<_>>()?;
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def_id)
                .instantiate_identity()
                .skip_normalization(),
        );
        let inputs = signature.inputs().to_vec();
        let site = CallSite {
            span,
            fn_span: span,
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
        Some(self.call_item(
            &site,
            runtime,
            tcx.mk_args(&arguments),
            CallOperands::Resolved(operands),
        ))
    }
}
