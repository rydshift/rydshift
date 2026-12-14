//! A function pointer handed where the standard library takes a callable: a parameter of a type
//! parameter bounded by a function trait. A back end may hold a pointer otherwise than the
//! function it calls, as Swift holds its address beside it, and the library calls the function,
//! so each such argument is marked: it is the function the pointer holds.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgs, GenericArgsRef, TyKind};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::types::{Captures, Type};

use super::site::CallOperands;
use crate::resolve::body::BodyResolver;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// `operands`, of a call of the library's `def_id` at `generic_args`, each that is a function
    /// pointer where the callee takes a callable marked as the function it holds.
    pub(in crate::resolve) fn pointer_functions<'operands>(
        &mut self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        operands: CallOperands<'operands>,
    ) -> CallOperands<'operands> {
        let tcx = self.resolver.tcx;
        if self.resolver.is_user(def_id) || !tcx.def_kind(def_id).is_fn_like() {
            return operands;
        }
        let declared = tcx.fn_sig(def_id).instantiate_identity().skip_binder();
        let instantiated = tcx
            .fn_sig(def_id)
            .instantiate(tcx, generic_args)
            .skip_binder();
        let identity = GenericArgs::identity_for_item(tcx, def_id);
        let callables: Vec<bool> = declared
            .inputs()
            .iter()
            .zip(instantiated.inputs())
            .map(|(declared, instantiated)| {
                matches!(declared.kind(), TyKind::Param(_))
                    && matches!(instantiated.kind(), TyKind::FnPtr(..))
                    && self
                        .resolver
                        .clauses(def_id, identity)
                        .into_iter()
                        .filter_map(|clause| clause.as_trait_clause())
                        .any(|clause| {
                            clause.self_ty().skip_binder() == *declared
                                && tcx.fn_trait_kind_from_def_id(clause.def_id()).is_some()
                        })
            })
            .collect();
        if !callables.contains(&true) {
            return operands;
        }
        let resolved = self.resolved_operands(operands);
        CallOperands::Resolved(
            resolved
                .into_iter()
                .enumerate()
                .map(|(position, operand)| {
                    if callables.get(position) == Some(&true) {
                        pointer_function(operand)
                    } else {
                        operand
                    }
                })
                .collect(),
        )
    }
}

/// `operand`, a function pointer, as the function it holds.
pub(super) fn pointer_function(operand: Expression) -> Expression {
    let Type::Function {
        params,
        output,
        captures: Captures::Pointer,
        cloning,
        caller,
    } = &operand.ty
    else {
        return operand;
    };
    let ty = Type::Function {
        params: params.clone(),
        output: output.clone(),
        captures: Captures::None,
        cloning: *cloning,
        caller: *caller,
    };
    let span = operand.span;
    Expression {
        kind: ExpressionKind::Coerce {
            kind: CoercionKind::PointerFunction,
            operand: Box::new(operand),
        },
        ty,
        span,
    }
}
