//! A function of the standard library, or a method of a standard trait, used as a value: a
//! closure that calls it with its parameters, the call resolved as any call is.

use rustc_hir::def_id::DefId;
use rustc_middle::thir::ExprId;
use rustc_middle::ty::{GenericArgsRef, Ty, TyKind, Unnormalized};
use rustc_span::Span;
use rydshift_ir::expression::{CallReceiver, ClosureKind, Expression, ExpressionKind};
use rydshift_ir::item::Param;
use rydshift_ir::symbol::CallerLocation;
use rydshift_ir::types::Ty as IrTy;
use rydshift_ir::types::{CallerTracking, Captures, Cloning, Type};

use super::super::body::{BodyResolver, FnTrait};
use super::called::trait_site;
use super::site::{CallOperands, CallSite};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The closure that stands for `def_id` at `generic_args`, the value `id`.
    pub(in crate::resolve) fn function_value(
        &mut self,
        id: ExprId,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
    ) -> ExpressionKind {
        let caller = self.value_caller(id, def_id, generic_args);
        self.calling_closure(self.thir[id].span, def_id, generic_args, caller)
            .closure
    }

    /// The closure that calls `def_id` at `generic_args` with its parameters, handing it
    /// `caller`, and the types of what it takes and gives.
    pub(in crate::resolve) fn calling_closure(
        &mut self,
        span: Span,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        caller: Option<CallerLocation>,
    ) -> CallingClosure<'tcx> {
        self.coercing_closure(span, def_id, generic_args, caller, &[])
    }

    /// The closure `calling_closure` makes, which takes each reference to a trait object of
    /// `objects`, by its place, as a reference to the type there, coerced to the object.
    pub(in crate::resolve) fn coercing_closure(
        &mut self,
        span: Span,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        caller: Option<CallerLocation>,
        objects: &[(usize, Ty<'tcx>)],
    ) -> CallingClosure<'tcx> {
        let tcx = self.resolver.tcx;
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
        let mut params: Vec<Param> = Vec::new();
        let mut operands = Vec::new();
        for (index, input) in inputs.iter().enumerate() {
            let source = objects.iter().find(|(place, _)| *place == index).and_then(
                |(_, value)| match input.kind() {
                    TyKind::Ref(_, _, mutability) => Some(Ty::new_ref(
                        tcx,
                        tcx.lifetimes.re_erased,
                        *value,
                        *mutability,
                    )),
                    _ => None,
                },
            );
            let ty = self.ty(source.unwrap_or(*input), span);
            let local = self.declare(None, &format!("argument{index}"), ty.clone(), false, span);
            let operand = Expression {
                kind: ExpressionKind::Local(local),
                ty: ty.clone(),
                span: at,
            };
            operands.push(match source {
                Some(source) => Expression {
                    kind: ExpressionKind::Coerce {
                        kind: self.trait_object_coercion(source, *input, span),
                        operand: Box::new(operand),
                    },
                    ty: self.ty(*input, span),
                    span: at,
                },
                None => operand,
            });
            params.push(Param {
                local,
                ty,
                span: at,
                pattern: None,
            });
        }
        let site = CallSite {
            span,
            fn_span: self.resolver.tcx.def_span(def_id),
            output,
            operands: inputs.clone(),
            underlying: inputs.clone(),
            thir: None,
        };
        let mut body = self.call_item(
            &site,
            def_id,
            generic_args,
            CallOperands::Resolved(operands),
        );
        if let ExpressionKind::Call { call, .. } = &mut body.kind {
            call.caller = caller;
        }
        CallingClosure {
            closure: ExpressionKind::Closure {
                kind: ClosureKind::StandardFunction,
                params,
                body: Box::new(body),
                captures: Vec::new(),
                lent: Vec::new(),
                borrowed: Vec::new(),
                clone: None,
            },
            inputs,
            output,
        }
    }
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The closure that calls a value of the function trait `through` as `def_id`, its method at
    /// `generic_args`, does, taking the value and then each field of the method's tuple of
    /// arguments, and its type; or nothing where the method takes no tuple.
    pub(in crate::resolve) fn calling_function(
        &mut self,
        span: Span,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        through: FnTrait,
    ) -> Option<(CallingClosure<'tcx>, Type)> {
        let tcx = self.resolver.tcx;
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def_id)
                .instantiate(tcx, generic_args)
                .skip_normalization(),
        );
        let normalized = |ty| {
            tcx.try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(ty))
                .unwrap_or(ty)
        };
        let [callee, arguments] = signature.inputs() else {
            return None;
        };
        let TyKind::Tuple(fields) = normalized(*arguments).kind() else {
            return None;
        };
        let inputs: Vec<Ty<'tcx>> = std::iter::once(normalized(*callee))
            .chain(fields.iter())
            .collect();
        let output = normalized(signature.output());
        let at = self.resolver.span(span);
        let mut params: Vec<Param> = Vec::new();
        let mut operands = Vec::new();
        for (index, input) in inputs.iter().enumerate() {
            let ty = self.ty(*input, span);
            let local = self.declare(None, &format!("argument{index}"), ty.clone(), false, span);
            operands.push(Expression {
                kind: ExpressionKind::Local(local),
                ty: ty.clone(),
                span: at,
            });
            params.push(Param {
                local,
                ty,
                span: at,
                pattern: None,
            });
        }
        let mut operands = operands.into_iter();
        let callee = operands.next()?;
        let receiver = match through {
            FnTrait::FnOnce => CallReceiver::Consumed,
            FnTrait::Fn | FnTrait::FnMut => CallReceiver::Borrowed,
        };
        let answer = self.ty(output, span);
        let ty = Type::Function {
            params: params.iter().map(|param| param.ty.clone()).collect(),
            output: IrTy::new(answer.clone()),
            captures: Captures::None,
            cloning: Cloning::Shares,
            caller: CallerTracking::Own,
        };
        // The island makes the call, from code the program does not see, so a `#[track_caller]`
        // value is handed the site of the function the island was called at.
        let body = Expression {
            kind: ExpressionKind::CallValue {
                callee: Box::new(callee),
                arguments: operands.collect(),
                receiver,
                caller: Some(self.caller(span)),
                trait_caller: Some(trait_site(through)),
            },
            ty: answer,
            span: at,
        };
        let closure = CallingClosure {
            closure: ExpressionKind::Closure {
                kind: ClosureKind::StandardFunction,
                params,
                body: Box::new(body),
                captures: Vec::new(),
                lent: Vec::new(),
                borrowed: Vec::new(),
                clone: None,
            },
            inputs,
            output,
        };
        Some((closure, ty))
    }
}

/// A closure that calls a function with its parameters, and the types of what it takes and
/// gives.
pub(in crate::resolve) struct CallingClosure<'tcx> {
    pub(in crate::resolve) closure: ExpressionKind,
    pub(in crate::resolve) inputs: Vec<Ty<'tcx>>,
    pub(in crate::resolve) output: Ty<'tcx>,
}
