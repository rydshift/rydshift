//! `.await`: rustc writes it as a `loop` of a `match` on the future's `poll`, breaking with what
//! `Ready` holds, and of the task's context taken again from a `yield`. Its value is written as
//! the poll itself, looped until it is not `Pending`.

use oxc_ast::ast::BinaryOperator;
use rydshift_ir::backend::Codegen;
use rydshift_ir::body::Statement;
use rydshift_ir::constructor::TaggedVariant;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::symbol::TargetId;

use super::TsCodegen;
use super::body::Dest;
use super::runtime::javascript::AdtField;

impl<'a> TsCodegen<'_, 'a> {
    /// The poll and what takes the context again, where `body` is the body of the loop `id`
    /// rustc wrote for an `.await`, as it writes them.
    pub(super) fn awaited(id: TargetId, body: &Expression) -> Option<(&Expression, &Expression)> {
        let ExpressionKind::Block(block) = &body.kind else {
            return None;
        };
        let (
            [
                Statement::Expression(polled),
                Statement::Expression(resumed),
            ],
            None,
        ) = (block.statements.as_slice(), &block.tail)
        else {
            return None;
        };
        let ExpressionKind::Match { scrutinee, arms } = &polled.kind else {
            return None;
        };
        let [ready, pending] = arms.as_slice() else {
            return None;
        };
        let breaks = matches!(
            &ready.body.kind,
            ExpressionKind::Break { target, value: Some(_) } if *target == id
        );
        let waits = matches!(
            &pending.body.kind,
            ExpressionKind::Block(waiting) if waiting.statements.is_empty() && waiting.tail.is_none()
        );
        let resumes = matches!(
            &resumed.kind,
            ExpressionKind::Assign { value, .. } if matches!(value.kind, ExpressionKind::Yield(_))
        );
        (breaks && waits && resumes && ready.guard.is_none() && pending.guard.is_none())
            .then_some((scrutinee.as_ref(), resumed))
    }

    /// `while ((polled = poll).tag === "Pending") resume;`, delivering what `Ready` holds.
    pub(super) fn await_into(
        &self,
        poll: &Expression,
        resume: &Expression,
        value: &Expression,
        dest: &Dest,
    ) {
        let js = &self.js;
        let polled = self.temp("polled");
        self.push(js.let_decl(&polled, Some(self.compile_type(&poll.ty)), None, false));
        let statements = self.collect(|| {
            self.expression_into(poll, &Dest::Assign(polled.clone()));
            let ready = js.binary(
                js.member(js.ident(&polled), AdtField::Tag.as_str()),
                BinaryOperator::StrictInequality,
                js.string(TaggedVariant::PollPending.tag()),
            );
            self.push(js.if_stmt(ready, vec![js.break_stmt(None)], None));
            self.expression_into(resume, &Dest::Discard);
        });
        self.push(js.while_stmt(js.bool(true), statements));
        self.deliver(dest, js.index(js.ident(&polled), js.number(0.0)), &value.ty);
    }
}
