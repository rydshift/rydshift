//! Control flow: conditions, matches, loops and assignment.

use rustc_hir::MatchSource;
use rustc_middle::mir::BinOp;
use rustc_middle::thir::{ExprId, ExprKind};
use rustc_middle::ty::TyKind;

use super::super::body::BodyResolver;
use super::super::for_loops::for_loop_parts;
use super::helpers::{binary_op, branch_operand, residual_target_error};
use crate::ir::expression::{Expression, ExpressionKind, MatchArm};
use crate::ir::std_item::StdTrait;

impl<'tcx> BodyResolver<'_, 'tcx> {
    pub(super) fn control_expression(&mut self, id: ExprId, copied_place: bool) -> Expression {
        let thir = self.thir;
        let expr = &thir[id];
        let span = expr.span;
        let kind = match &expr.kind {
            ExprKind::If {
                if_then_scope,
                cond,
                then,
                else_opt,
            } => {
                let condition = Box::new(self.expr(*cond));
                let then = Box::new(self.expr(*then));
                ExpressionKind::If {
                    scope: self.temporary_scope_id(*if_then_scope),
                    condition,
                    then,
                    otherwise: else_opt.map(|otherwise| Box::new(self.expr(otherwise))),
                }
            }
            ExprKind::Match {
                scrutinee,
                arms,
                match_source: MatchSource::TryDesugar(_),
            } => match branch_operand(thir, *scrutinee) {
                Some(operand) => {
                    let operand_ty = thir[operand].ty;
                    let error_conversion = if let (TyKind::Adt(_, arguments), Some(target_error)) =
                        (operand_ty.kind(), residual_target_error(thir, arms))
                    {
                        match arguments.types().nth(1) {
                            Some(error) if error != target_error => {
                                Some(self.prove(StdTrait::From, target_error, &[error], span))
                            }
                            _ => None,
                        }
                    } else {
                        None
                    };
                    ExpressionKind::Try {
                        operand: Box::new(self.expr(operand)),
                        error_conversion,
                    }
                }
                None => return self.unresolved(id, "this `?` desugaring"),
            },
            ExprKind::Match {
                scrutinee,
                arms,
                match_source: MatchSource::ForLoopDesugar,
            } => match for_loop_parts(thir, *scrutinee, arms) {
                Some((scope, iterable, pattern, body)) => {
                    self.for_expression(scope, iterable, pattern, body)
                }
                None => return self.unresolved(id, "this `for` loop"),
            },
            ExprKind::Match {
                scrutinee, arms, ..
            } => {
                let matched = self.expr(*scrutinee);
                let consumed = arms
                    .iter()
                    .all(|arm| self.pattern_consumes(&thir[*arm].pattern));
                let arms: Vec<MatchArm> = arms
                    .iter()
                    .map(|arm| {
                        let arm = &thir[*arm];
                        // The pattern is resolved first: the guard and the body see its bindings.
                        let pattern = self.pattern(&arm.pattern);
                        let guard = arm.guard.map(|guard| self.expr(guard));
                        let body = self.expr(arm.body);
                        MatchArm {
                            pattern,
                            guard,
                            // The temporaries of an arm's body are dropped where the arm ends.
                            body: self.close_scope(arm.scope, body),
                        }
                    })
                    .collect();
                let scrutinee = Box::new(self.matched(
                    *scrutinee,
                    matched,
                    arms.iter().map(|arm| &arm.pattern),
                    consumed,
                ));
                ExpressionKind::Match { scrutinee, arms }
            }
            ExprKind::Block { block } if thir[*block].targeted_by_break => {
                let ty = self.ty(expr.ty, span);
                self.labelled_block(*block, ty, self.resolver.span(span))
            }
            ExprKind::Block { block } => ExpressionKind::Block(self.block(*block)),
            ExprKind::Assign { lhs, rhs } => ExpressionKind::Assign {
                target: Box::new(self.expr(*lhs)),
                value: Box::new(self.expr(*rhs)),
            },
            ExprKind::AssignOp { op, lhs, rhs } => match binary_op(BinOp::from(*op)) {
                Some(op) => ExpressionKind::AssignOp {
                    op,
                    target: Box::new(self.expr(*lhs)),
                    value: Box::new(self.expr(*rhs)),
                },
                None => return self.unresolved(id, "this operator"),
            },
            ExprKind::Return { value } => {
                ExpressionKind::Return(value.map(|value| Box::new(self.expr(value))))
            }
            ExprKind::Loop { body } => self.loop_expression(None, *body),
            ExprKind::Break { label, value } => match self.break_target(*label) {
                Some(target) => ExpressionKind::Break {
                    target,
                    value: value.map(|value| Box::new(self.expr(value))),
                },
                None => return self.unresolved(id, "a break target"),
            },
            ExprKind::Continue { label } => match self.break_target(*label) {
                Some(target) => ExpressionKind::Continue { target },
                None => return self.unresolved(id, "a continue target"),
            },
            _ => return self.unresolved(id, "this expression"),
        };
        let expression = Expression {
            kind,
            ty: self.ty(expr.ty, span),
            span: self.resolver.span(span),
        };
        if copied_place {
            Expression {
                ty: expression.ty.clone(),
                span: expression.span,
                kind: ExpressionKind::Copy {
                    operand: Box::new(expression),
                    bound_parts: self.copy_bound_parts(expr.ty, span),
                },
            }
        } else {
            expression
        }
    }
}
