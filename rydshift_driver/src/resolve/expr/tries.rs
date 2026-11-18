//! `?`: what it is applied to, and what a failure returns as.

use rustc_attr_ir::LangItem;
use rustc_middle::thir::{ArmId, ExprId};
use rustc_middle::ty::{Ty, TyKind};
use rustc_span::sym;
use rydshift_ir::expression::{Expression, ExpressionKind, TryType};
use rydshift_ir::std_item::{StdTrait, StdType};

use super::super::body::BodyResolver;
use super::super::for_loops::call_operand;
use super::super::paths::std_path;
use super::helpers::residual_type;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Whether rustc's `?` match calls a user-defined `Try` or residual conversion.
    pub(super) fn custom_try_expression(&self, scrutinee: ExprId, arms: &[ArmId]) -> bool {
        let thir = self.thir;
        let (Some(operand), Some(residual)) =
            (call_operand(thir, scrutinee), residual_type(thir, arms))
        else {
            return false;
        };
        self.try_type(thir[operand].ty).is_none() || self.try_type(residual).is_none()
    }

    /// The `?` rustc desugars to the match of `scrutinee` with `arms`.
    pub(super) fn try_expression(
        &mut self,
        id: ExprId,
        scrutinee: ExprId,
        arms: &[ArmId],
    ) -> Result<ExpressionKind, Box<Expression>> {
        let thir = self.thir;
        let (Some(operand), Some(residual)) =
            (call_operand(thir, scrutinee), residual_type(thir, arms))
        else {
            return Err(Box::new(self.unresolved(id, "this `?` desugaring")));
        };
        let operand_ty = thir[operand].ty;
        let Some((_, error)) = self.try_type(operand_ty) else {
            return Err(Box::new(
                self.unresolved(id, &format!("`?` on `{operand_ty}`")),
            ));
        };
        let Some((returns, target_error)) = self.try_type(residual) else {
            return Err(Box::new(
                self.unresolved(id, &format!("`?` in what returns `{residual}`")),
            ));
        };
        let span = thir[id].span;
        let error_conversion = match (error, target_error) {
            (Some(error), Some(target_error)) if error != target_error => {
                Some(self.prove(StdTrait::From, target_error, &[error], span))
            }
            _ => None,
        };
        Ok(ExpressionKind::Try {
            operand: Box::new(self.expr(operand)),
            returns,
            error_conversion: error_conversion.map(Box::new),
        })
    }

    /// Which of the types `?` is made of `ty` is, and the error a `Result` in it holds. In a
    /// short-circuiting fold an impl writes its own of, a type of its parameters is the fold's
    /// result, or what its default makes of it, both the runtime's flow.
    fn try_type(&self, ty: Ty<'tcx>) -> Option<(TryType, Option<Ty<'tcx>>)> {
        let tcx = self.resolver.tcx;
        if matches!(ty.kind(), TyKind::Param(_) | TyKind::Alias(..))
            && self.resolver.resolving_short_circuiting_fold()
        {
            return Some((TryType::Flow, None));
        }
        let TyKind::Adt(adt, arguments) = ty.kind() else {
            return None;
        };
        if tcx.is_diagnostic_item(sym::Option, adt.did()) {
            return Some((TryType::Option, None));
        }
        if tcx.is_diagnostic_item(sym::Result, adt.did()) {
            return Some((TryType::Result, arguments.types().nth(1)));
        }
        if StdType::parse(&std_path(tcx, adt.did())) == Some(StdType::ControlFlow) {
            return Some((TryType::ControlFlow, arguments.types().next()));
        }
        if !tcx.is_lang_item(adt.did(), LangItem::Poll) {
            return None;
        }
        let polled = arguments.types().next()?;
        match self.try_type(polled)? {
            (TryType::Result, error) => Some((TryType::PollResult, error)),
            (TryType::ControlFlow | TryType::Flow, _) => None,
            (TryType::Option, _) => {
                let TyKind::Adt(_, held) = polled.kind() else {
                    return None;
                };
                match self.try_type(held.types().next()?)? {
                    (TryType::Result, error) => Some((TryType::PollOptionResult, error)),
                    (
                        TryType::Option
                        | TryType::ControlFlow
                        | TryType::PollResult
                        | TryType::PollOptionResult
                        | TryType::Flow,
                        _,
                    ) => None,
                }
            }
            (TryType::PollResult | TryType::PollOptionResult, _) => None,
        }
    }
}
