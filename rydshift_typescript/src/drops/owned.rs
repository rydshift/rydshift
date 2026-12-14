//! Drops of values no scope owns: an operand waiting for its consumer, and the value an
//! assignment replaces.

use rustc_hash::FxHashSet;

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::expression::{Expression, ExpressionKind, PlaceStep};
use rydshift_ir::item::ConstantRead;
use rydshift_ir::places::Storage;
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::{DropSupport, TsCodegen};

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn needs_drop(&self, ty: &Type) -> bool {
        self.drop_support(ty, &mut FxHashSet::default()) != DropSupport::None
    }

    /// Whether a value of `ty`, or the value a reference of type `ty` leads to, has drop glue.
    pub(crate) fn carries_drop_glue(&self, ty: &Type) -> bool {
        self.needs_drop(ty.peel_references())
    }

    /// Whether `expression`, as an operand, leaves this function holding a value with drop glue
    /// until its consumer takes it: a temporary, or a local that is moved out.
    pub(crate) fn holds_droppable(&self, expression: &Expression) -> bool {
        let owned = match expression.place_step() {
            None => !matches!(
                &expression.kind,
                ExpressionKind::Constant {
                    read: ConstantRead::Shared | ConstantRead::Copied,
                    ..
                } | ExpressionKind::Temporary { .. }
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

    /// The statement that drops `value`. A type with no drop glue has none.
    pub(crate) fn drop_statement(
        &self,
        ty: &Type,
        value: JsExpression<'a>,
    ) -> Option<Statement<'a>> {
        match self.drop_support(ty, &mut FxHashSet::default()) {
            DropSupport::None => None,
            DropSupport::Plain => self.drop_call(ty, value),
        }
    }

    /// `until`, then `then`, in a `try` whose `finally` drops `held` when `until` did not run to
    /// its end: until then the value is this code's to drop, and after it, it is where `then`
    /// puts it.
    pub(crate) fn dropped_unless_completed(
        &self,
        held: &str,
        ty: &Type,
        until: Vec<Statement<'a>>,
        then: Vec<Statement<'a>>,
    ) -> Vec<Statement<'a>> {
        let js = &self.js;
        let Some(drop) = self.drop_statement(ty, js.ident(held)) else {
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
    pub(crate) fn assign_dropping_local(
        &self,
        local: LocalId,
        value: JsExpression<'a>,
        storage: Option<&Storage>,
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
        // The object of a local pointers are made of stays, so what it held is dropped before it
        // takes the new value, which is made first.
        let value = match storage {
            Some(storage) => {
                let new = self.spill("new", value, &declared.ty);
                self.overwritten(js.ident(&old), js.ident(&new), storage, span)
            }
            None => value,
        };
        let store: Vec<Statement<'a>> =
            std::iter::once(js.expr_stmt(js.assign(js.target_ident(&name), value)))
                .chain(
                    flag.as_ref()
                        .map(|flag| js.expr_stmt(js.assign(js.target_ident(flag), js.bool(true)))),
                )
                .collect();
        let after = if storage.is_some() {
            Some(store)
        } else {
            for statement in store {
                self.push(statement);
            }
            None
        };
        // The old value is dropped field by field where a field of it had moved out, and the
        // local is whole again.
        let drops = self.replaced_part_drops(local, &[], &declared.ty, &old);
        let drops = match was_live {
            _ if drops.is_empty() => drops,
            Some(was_live) => vec![js.if_stmt(js.ident(&was_live), drops, None)],
            None => drops,
        };
        match after {
            Some(store) => self.push(self.cleanup(drops, store)),
            None if drops.len() > 1 => self.push(js.block(drops)),
            None => {
                for drop in drops {
                    self.push(drop);
                }
            }
        }
    }
}
