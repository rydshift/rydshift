//! A function of the standard library, or a method of a standard trait, used as a value: a
//! closure that calls it with its parameters, the call resolved as any call is.

use rustc_hir::def_id::DefId;
use rustc_middle::thir::ExprId;
use rustc_middle::ty::{GenericArgsRef, Unnormalized};
use rydshift_ir::expression::{ClosureKind, Expression, ExpressionKind};
use rydshift_ir::item::Param;

use super::super::body::BodyResolver;
use super::site::{CallOperands, CallSite};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The closure that stands for `def_id` at `generic_args`, the value `id`.
    pub(in crate::resolve) fn function_value(
        &mut self,
        id: ExprId,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
    ) -> ExpressionKind {
        let tcx = self.resolver.tcx;
        let span = self.thir[id].span;
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def_id)
                .instantiate(tcx, generic_args)
                .skip_normalization(),
        );
        let normalized = |ty| {
            tcx.try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(ty))
                .unwrap_or(ty)
        };
        let inputs: Vec<_> = signature
            .inputs()
            .iter()
            .map(|input| normalized(*input))
            .collect();
        let output = normalized(signature.output());
        let at = self.resolver.span(span);
        let params: Vec<Param> = inputs
            .iter()
            .enumerate()
            .map(|(index, input)| {
                let ty = self.ty(*input, span);
                let local =
                    self.declare(None, &format!("argument{index}"), ty.clone(), false, span);
                Param {
                    local,
                    ty,
                    span: at,
                    pattern: None,
                }
            })
            .collect();
        let operands = params
            .iter()
            .map(|param| Expression {
                kind: ExpressionKind::Local(param.local),
                ty: param.ty.clone(),
                span: at,
            })
            .collect();
        let site = CallSite {
            span,
            fn_span: self.resolver.tcx.def_span(def_id),
            output,
            operands: inputs.clone(),
            underlying: inputs,
            thir: None,
        };
        let mut body = self.call_item(
            &site,
            def_id,
            generic_args,
            CallOperands::Resolved(operands),
        );
        if let ExpressionKind::Call { call, .. } = &mut body.kind {
            call.caller = self.value_caller(id, def_id, generic_args);
        }
        ExpressionKind::Closure {
            kind: ClosureKind::StandardFunction,
            params,
            body: Box::new(body),
            captures: Vec::new(),
            lent: Vec::new(),
            borrowed: Vec::new(),
            clone: None,
        }
    }
}
