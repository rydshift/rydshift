//! `?`: what it is applied to, and what a failure returns as.

use rustc_hir::attrs::lang_items::LangItem;
use rustc_middle::thir::{ArmId, ExprId};
use rustc_middle::ty::{Ty, TyKind};
use rustc_span::sym;

use super::super::body::BodyResolver;
use super::super::for_loops::call_operand;
use super::helpers::residual_type;
use crate::ir::expression::{Expression, ExpressionKind, TryType};
use crate::ir::std_item::StdTrait;

impl<'tcx> BodyResolver<'_, 'tcx> {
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
            error_conversion,
        })
    }

    /// Which of the types `?` is made of `ty` is, and the error a `Result` in it holds.
    fn try_type(&self, ty: Ty<'tcx>) -> Option<(TryType, Option<Ty<'tcx>>)> {
        let tcx = self.resolver.tcx;
        let TyKind::Adt(adt, arguments) = ty.kind() else {
            return None;
        };
        if tcx.is_diagnostic_item(sym::Option, adt.did()) {
            return Some((TryType::Option, None));
        }
        if tcx.is_diagnostic_item(sym::Result, adt.did()) {
            return Some((TryType::Result, arguments.types().nth(1)));
        }
        if !tcx.is_lang_item(adt.did(), LangItem::Poll) {
            return None;
        }
        let polled = arguments.types().next()?;
        match self.try_type(polled)? {
            (TryType::Result, error) => Some((TryType::PollResult, error)),
            (TryType::Option, _) => {
                let TyKind::Adt(_, held) = polled.kind() else {
                    return None;
                };
                match self.try_type(held.types().next()?)? {
                    (TryType::Result, error) => Some((TryType::PollOptionResult, error)),
                    (TryType::Option | TryType::PollResult | TryType::PollOptionResult, _) => None,
                }
            }
            (TryType::PollResult | TryType::PollOptionResult, _) => None,
        }
    }
}
