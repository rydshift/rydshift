//! Match expression control flow.

use oxc_ast::ast::LogicalOperator;
use rydshift_ir::body::MoveSite;
use rydshift_ir::expression::{Expression, MatchArm};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::body::Dest;

impl TsCodegen<'_, '_> {
    fn mark_matched(&self, matched: &str) {
        self.push(
            self.js.expr_stmt(
                self.js
                    .assign(self.js.target_ident(matched), self.js.bool(true)),
            ),
        );
    }

    pub(crate) fn match_into(&self, scrutinee: &Expression, arms: &[MatchArm], dest: &Dest) {
        if self.reject_untracked_move(scrutinee) {
            return;
        }
        let scrutinee_place = self.matched_place(scrutinee, arms.iter().map(|arm| &arm.pattern));
        let matched = self.temp("matched");
        self.push(self.js.let_decl(
            &matched,
            Some(self.js.ty_boolean()),
            Some(self.js.bool(false)),
            false,
        ));
        for arm in arms {
            self.declare_pattern_bindings(&arm.pattern);
            let outer = self.guarded_bindings.replace(arm.guard.is_some());
            let pattern = self.pattern_place_condition(&arm.pattern, &scrutinee_place);
            self.guarded_bindings.set(outer);
            let mut drop_locals = Vec::new();
            self.pattern_drop_locals(&arm.pattern, &mut drop_locals);
            let condition = self.js.logical(
                self.js.not(self.js.ident(&matched)),
                LogicalOperator::And,
                pattern,
            );
            let body =
                self.collect(|| {
                    if let Some(guard) = &arm.guard {
                        let guard = self.compile_expr(guard);
                        let guarded =
                            self.collect(|| {
                                // What the guard borrowed, the arm owns once it passes.
                                for local in &drop_locals {
                                    let flag = self.drop_flags.borrow().get(local).cloned();
                                    if let Some(flag) = flag {
                                        self.push(self.js.expr_stmt(self.js.assign(
                                            self.js.target_ident(&flag),
                                            self.js.bool(true),
                                        )));
                                    }
                                }
                                self.mark_matched(&matched);
                                self.mark_moved_parts(MoveSite::Matched(arm.body.span));
                                self.expression_into(&arm.body, dest);
                            });
                        self.push(self.js.if_stmt(guard, guarded, None));
                    } else {
                        self.mark_matched(&matched);
                        self.mark_moved_parts(MoveSite::Matched(arm.body.span));
                        self.expression_into(&arm.body, dest);
                    }
                });
            let body = self.wrap_local_drops(&drop_locals, body);
            self.push(self.js.if_stmt(condition, body, None));
        }
        let fallback = self.collect(|| {
            // A match the type checker proved exhaustive has no site of its own to panic at.
            let unreachable = self.literal_panic(
                self.js
                    .string("internal error: entered unreachable code: no match arm matched"),
                None,
            );
            self.deliver(dest, unreachable, &Type::Never);
        });
        // An arm of type `()` may run to its end without returning.
        let returns =
            matches!(dest, Dest::Return) && arms.iter().all(|arm| arm.body.ty != Type::Unit);
        if returns {
            for statement in fallback {
                self.push(statement);
            }
        } else {
            self.push(
                self.js
                    .if_stmt(self.js.not(self.js.ident(&matched)), fallback, None),
            );
        }
    }
}
