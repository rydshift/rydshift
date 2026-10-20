//! Drops of values no scope owns: an operand waiting for its consumer, and the value an
//! assignment replaces.

use std::collections::HashSet;

use oxc_ast::ast::{Expression as JsExpression, Statement};

use super::{DropSupport, TsCodegen};
use crate::ir::expression::{Expression, ExpressionKind, PlaceStep};
use crate::ir::item::ConstantRead;
use crate::ir::symbol::{LocalId, SpanId};
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn needs_drop(&self, ty: &Type) -> bool {
        self.drop_support(ty, &mut HashSet::new()) != DropSupport::None
    }

    /// Whether a value of `ty`, or the value a reference of type `ty` leads to, has drop glue.
    pub(in crate::codegen::typescript) fn carries_drop_glue(&self, ty: &Type) -> bool {
        self.needs_drop(ty.peel_references())
    }

    /// Whether `expression`, as an operand, leaves this function holding a value with drop glue
    /// until its consumer takes it: a temporary, or a local that is moved out.
    pub(in crate::codegen::typescript) fn holds_droppable(&self, expression: &Expression) -> bool {
        let owned = match expression.place_step() {
            None => !matches!(
                &expression.kind,
                ExpressionKind::Constant {
                    read: ConstantRead::Shared | ConstantRead::Copied,
                    ..
                }
            ),
            Some(PlaceStep::Local(local)) => self
                .body
                .get()
                .is_some_and(|body| body.moves_local_at(local, expression.span)),
            Some(
                PlaceStep::Field(_)
                | PlaceStep::StdField(_)
                | PlaceStep::Index { .. }
                | PlaceStep::Deref(_)
                | PlaceStep::Copy(_),
            ) => false,
        };
        owned && self.needs_drop(&expression.ty)
    }

    /// The statement that drops `value`. A type with no drop glue has none, and one whose glue
    /// goes through a container is rejected at `span`.
    pub(in crate::codegen::typescript) fn drop_statement(
        &self,
        ty: &Type,
        value: JsExpression<'a>,
        span: SpanId,
    ) -> Option<Statement<'a>> {
        match self.drop_support(ty, &mut HashSet::new()) {
            DropSupport::None => None,
            DropSupport::Plain => self.drop_call(ty, value),
            DropSupport::Unsupported => {
                self.reject_unsupported_drop(ty, span);
                None
            }
        }
    }

    /// `until`, then `then`, in a `try` whose `finally` drops `held` when `until` did not run to
    /// its end: until then the value is this code's to drop, and after it, it is where `then`
    /// puts it.
    pub(in crate::codegen::typescript) fn dropped_unless_completed(
        &self,
        held: &str,
        ty: &Type,
        span: SpanId,
        until: Vec<Statement<'a>>,
        then: Vec<Statement<'a>>,
    ) -> Vec<Statement<'a>> {
        let js = &self.js;
        let Some(drop) = self.drop_statement(ty, js.ident(held), span) else {
            return until.into_iter().chain(then).collect();
        };
        let flag = self.temp("live");
        let mut body = until;
        body.push(js.expr_stmt(js.assign(js.target_ident(&flag), js.bool(false))));
        body.extend(then);
        vec![
            js.let_decl(&flag, None, Some(js.bool(true)), false),
            self.cleanup(body, vec![js.if_stmt(js.ident(&flag), vec![drop], None)]),
        ]
    }

    /// Stores `value` in a local with drop glue. The old value is dropped once the new one is in
    /// place, so a panic in its `drop` leaves the local holding the new value.
    pub(in crate::codegen::typescript) fn assign_dropping_local(
        &self,
        local: LocalId,
        value: JsExpression<'a>,
        span: SpanId,
    ) {
        let js = &self.js;
        let Some(declared) = self.body.get().and_then(|body| body.local(local)) else {
            return;
        };
        let Some(name) = self.local_name(local) else {
            return;
        };
        let old = self.spill("old", js.ident(&name), &declared.ty);
        let flag = self.drop_flags.borrow().get(&local).cloned();
        let was_live = flag.as_ref().map(|flag| {
            let was_live = self.temp("was");
            self.push(js.let_decl(&was_live, None, Some(js.ident(flag)), true));
            was_live
        });
        self.push(js.expr_stmt(js.assign(js.target_ident(&name), value)));
        if let Some(flag) = &flag {
            self.push(js.expr_stmt(js.assign(js.target_ident(flag), js.bool(true))));
        }
        if self.drop_support(&declared.ty, &mut HashSet::new()) == DropSupport::Unsupported {
            self.reject_unsupported_drop(&declared.ty, span);
            return;
        }
        // The old value is dropped field by field where a field of it had moved out, and the
        // local is whole again.
        let drops = self.replaced_part_drops(local, &[], &declared.ty, &old);
        if drops.is_empty() {
            return;
        }
        self.push(match was_live {
            Some(was_live) => js.if_stmt(js.ident(&was_live), drops, None),
            None if drops.len() == 1 => match drops.into_iter().next() {
                Some(drop) => drop,
                None => return,
            },
            None => js.block(drops),
        });
    }
}
