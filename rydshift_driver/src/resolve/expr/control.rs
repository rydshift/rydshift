//! Control flow: conditions, matches, loops and assignment.

use rustc_hir::MatchSource;
use rustc_middle::mir::BinOp;
use rustc_middle::thir::{ArmId, ExprId, ExprKind, StmtKind};
use rustc_middle::ty::TyKind;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal, MatchArm};

use super::super::body::BodyResolver;
use super::super::classify::crossing::proxies::adapters::takes_original;
use super::super::for_loops::for_loop_parts;
use super::helpers::{binary_op, binary_panics};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Whether the block `then` first hands over the body an adapted function has in the crate.
    fn keeps_original(&self, then: ExprId) -> bool {
        let ExprKind::Block { block } = &self.thir[self.strip_scopes(then)].kind else {
            return false;
        };
        let first = self.thir[*block].stmts.first();
        let Some(StmtKind::Expr { expr, .. }) = first.map(|first| &self.thir[*first].kind) else {
            return false;
        };
        let ExprKind::Call { fun, .. } = &self.thir[self.strip_scopes(*expr)].kind else {
            return false;
        };
        matches!(self.thir[*fun].ty.kind(), TyKind::FnDef(taking, _)
            if takes_original(self.resolver.tcx, *taking))
    }

    pub(super) fn control_expression(&mut self, id: ExprId, copied_place: bool) -> Expression {
        let thir = self.thir;
        let expr = &thir[id];
        let span = expr.span;
        let mark = self.pending_mark();
        let kind = match &expr.kind {
            // The body an adapted function has in the crate, which the island alone runs.
            ExprKind::If { then, .. } if self.keeps_original(*then) => {
                ExpressionKind::Literal(Literal::Unit)
            }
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
            } if self.custom_try_expression(*scrutinee, arms) => {
                self.match_expression(*scrutinee, arms)
            }
            ExprKind::Match {
                scrutinee,
                arms,
                match_source: MatchSource::TryDesugar(_),
            } => match self.try_expression(id, *scrutinee, arms) {
                Ok(kind) => kind,
                Err(unsupported) => return *unsupported,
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
            } => self.match_expression(*scrutinee, arms),
            ExprKind::Block { block } if thir[*block].targeted_by_break => {
                let ty = self.ty(expr.ty, span);
                self.labelled_block(*block, ty, self.resolver.span(span))
            }
            ExprKind::Block { block } => ExpressionKind::Block(self.block(*block)),
            ExprKind::Assign { lhs, rhs } => {
                let written = self.strip_scopes(*lhs);
                self.assigned.insert(written);
                ExpressionKind::Assign {
                    target: Box::new(self.expr(*lhs)),
                    value: Box::new(self.expr(*rhs)),
                }
            }
            ExprKind::AssignOp { op, lhs, rhs } => match binary_op(BinOp::from(*op)) {
                Some(op) => ExpressionKind::AssignOp {
                    op,
                    target: Box::new(self.expr(*lhs)),
                    value: Box::new(self.expr(*rhs)),
                    caller: binary_panics(
                        op,
                        thir[*lhs].ty,
                        self.resolver
                            .decided_for(self.owner.expect_local())
                            .overflow,
                    )
                    .then(|| self.caller(span)),
                },
                None => return self.unresolved(id, "this operator"),
            },
            ExprKind::Return { value } => {
                ExpressionKind::Return(value.map(|value| Box::new(self.expr(value))))
            }
            ExprKind::Loop { .. } => self.loop_expression(None, id),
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
        // A loop's layout is found by the span of the loop.
        let looped = matches!(expression.kind, ExpressionKind::For { .. });
        self.claim_pending(mark, looped.then_some(expression.span));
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

    fn match_expression(&mut self, scrutinee: ExprId, arms: &[ArmId]) -> ExpressionKind {
        let thir = self.thir;
        let matched = self.expr(scrutinee);
        // An arm whose pattern never matches is never taken.
        let taken: Vec<&ArmId> = arms
            .iter()
            .filter(|arm| !self.never_matches(&thir[**arm].pattern))
            .collect();
        let consumed = taken
            .iter()
            .all(|arm| self.pattern_consumes(&thir[**arm].pattern));
        let arms: Vec<MatchArm> = taken
            .into_iter()
            .map(|arm| {
                let arm = &thir[*arm];
                // The pattern is resolved first: the guard and the body see its bindings.
                let pattern = self.pattern(&arm.pattern);
                self.record_bound_parts(&arm.pattern, scrutinee);
                let guard = arm.guard.map(|guard| self.expr(guard));
                let body = self.expr(arm.body);
                MatchArm {
                    pattern,
                    guard,
                    body: self.close_scope(arm.scope, body),
                }
            })
            .collect();
        let scrutinee = Box::new(self.matched(
            scrutinee,
            matched,
            arms.iter().map(|arm| &arm.pattern),
            consumed,
        ));
        ExpressionKind::Match { scrutinee, arms }
    }
}
