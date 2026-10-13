//! Temporaries: values held in place and dropped where their scope ends.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement};

use super::TsCodegen;
use crate::codegen::traits::Codegen;
use crate::codegen::typescript::body::Dest;
use crate::codegen::typescript::expressions::properties::is_inert;
use crate::ir::body::MoveSite;
use crate::ir::expression::{Expression, TemporaryScope};
use crate::ir::symbol::{ScopeId, SpanId};
use crate::ir::types::Type;

/// The variable a temporary is kept in for its drop.
pub(in crate::codegen::typescript) struct Holder {
    name: String,
    ty: Type,
    span: SpanId,
}

/// An open scope and the temporaries that are dropped at its end, first made first.
pub(in crate::codegen::typescript) struct TemporaryFrame {
    scope: ScopeId,
    holders: Vec<Holder>,
}

/// An operand that owns a value while later operands of its consumer run.
pub(in crate::codegen::typescript) struct WaitingOperand {
    /// The frames that were open when the later operands began.
    frames: usize,
    /// Whether one of those operands made a temporary that outlives them.
    outlived: bool,
}

impl<'a> TsCodegen<'_, 'a> {
    /// Compiles `value`, the whole of scope `scope`, into `dest`.
    pub(in crate::codegen::typescript) fn scoped_into(
        &self,
        scope: ScopeId,
        value: &Expression,
        dest: &Dest,
    ) {
        self.open_frame(scope);
        let body = self.collect(|| self.expression_into(value, dest));
        let holders = self.close_frame();
        self.push_dropping(holders, body);
    }

    /// Compiles `value`, the whole of scope `scope`, to an expression.
    pub(in crate::codegen::typescript) fn scoped(
        &self,
        scope: ScopeId,
        value: &Expression,
    ) -> JsExpression<'a> {
        let js = &self.js;
        self.open_frame(scope);
        let mut compiled = None;
        let mut body = self.collect(|| compiled = Some(self.compile_expr(value)));
        let holders = self.close_frame();
        let compiled = match compiled {
            Some(compiled) => compiled,
            None => self.rejected(value.span, "rydshift: scoped value is missing"),
        };
        if holders.is_empty() {
            for statement in body {
                self.push(statement);
            }
            return compiled;
        }
        // The value is computed before the temporaries are dropped, and handed out after.
        let result = if matches!(value.ty, Type::Unit | Type::Never) {
            if !is_inert(&compiled) {
                body.push(js.expr_stmt(compiled));
            }
            js.undefined()
        } else {
            let slot = self.temp("v");
            self.push(js.let_decl(&slot, Some(self.compile_type(&value.ty)), None, false));
            body.push(js.expr_stmt(js.assign(js.target_ident(&slot), compiled)));
            js.ident(&slot)
        };
        self.push_dropping(holders, body);
        result
    }

    /// Compiles an `if` whose condition holds temporaries until the end of `then`. They are
    /// dropped before `otherwise` runs.
    pub(in crate::codegen::typescript) fn if_scoped_into(
        &self,
        scope: ScopeId,
        condition: &Expression,
        then: &Expression,
        otherwise: Option<&Expression>,
        dest: &Dest,
    ) {
        let js = &self.js;
        self.open_frame(scope);
        let mut test = None;
        let mut body = self.collect(|| test = Some(self.compile_expr(condition)));
        let then_body = self.collect(|| {
            self.mark_moved_parts(MoveSite::Matched(then.span));
            self.expression_into(then, dest);
        });
        let then_body = self.wrap_local_drops(&self.condition_drop_locals(condition), then_body);
        let holders = self.close_frame();
        let test = match test {
            Some(test) => test,
            None => self.rejected(condition.span, "rydshift: condition value is missing"),
        };
        let else_body =
            otherwise.map(|otherwise| self.collect(|| self.expression_into(otherwise, dest)));
        if holders.is_empty() {
            for statement in body {
                self.push(statement);
            }
            self.push(js.if_stmt(test, then_body, else_body));
            return;
        }
        match else_body {
            None => {
                body.push(js.if_stmt(test, then_body, None));
                self.push_dropping(holders, body);
            }
            Some(else_body) => {
                let skipped = self.temp("else");
                self.push(js.let_decl(&skipped, None, Some(js.bool(false)), false));
                let skip = js.expr_stmt(js.assign(js.target_ident(&skipped), js.bool(true)));
                body.push(js.if_stmt(test, then_body, Some(vec![skip])));
                self.push_dropping(holders, body);
                self.push(js.if_stmt(js.ident(&skipped), else_body, None));
            }
        }
    }

    /// Compiles a value that is used as a place. One with drop glue is kept for its drop in
    /// the scope it names.
    pub(in crate::codegen::typescript) fn temporary(
        &self,
        value: &Expression,
        scope: TemporaryScope,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let compiled = self.compile_expr(value);
        if !self.needs_drop(&value.ty) {
            return compiled;
        }
        let name = self.spill("t", compiled, &value.ty);
        let holder = Holder {
            name: self.temp("tmp"),
            ty: value.ty.clone(),
            span: value.span,
        };
        self.push(js.expr_stmt(js.assign(js.target_ident(&holder.name), js.ident(&name))));
        let frame = match scope {
            TemporaryScope::Scope(scope) => self
                .temporary_frames
                .borrow()
                .iter()
                .rposition(|frame| frame.scope == scope),
            TemporaryScope::Block => None,
        };
        for waiting in self.waiting_operands.borrow_mut().iter_mut() {
            if frame.is_none_or(|frame| frame < waiting.frames) {
                waiting.outlived = true;
            }
        }
        let held = match (scope, frame) {
            (TemporaryScope::Scope(_), Some(frame)) => self
                .temporary_frames
                .borrow_mut()
                .get_mut(frame)
                .map(|frame| frame.holders.push(holder)),
            (TemporaryScope::Scope(_), None) => None,
            (TemporaryScope::Block, _) => self
                .block_temporaries
                .borrow_mut()
                .last_mut()
                .map(|holders| holders.push(holder)),
        };
        if held.is_none() {
            self.error(
                value.span,
                format!(
                    "rydshift: a temporary of type `{}` is dropped at the end of a scope that is not generated yet",
                    self.drop_type_name(&value.ty)
                ),
            );
        }
        js.ident(&name)
    }

    /// Runs `build` for one statement of a block and returns the temporaries it extended to
    /// the rest of the block.
    pub(in crate::codegen::typescript) fn extended_temporaries(
        &self,
        build: impl FnOnce(),
    ) -> Vec<Holder> {
        self.block_temporaries.borrow_mut().push(Vec::new());
        build();
        self.block_temporaries
            .borrow_mut()
            .pop()
            .unwrap_or_default()
    }

    /// Runs `build` for the operands after one that owns a value, and reports whether they
    /// made a temporary that outlives them.
    pub(in crate::codegen::typescript) fn while_operand_waits(&self, build: impl FnOnce()) -> bool {
        let frames = self.temporary_frames.borrow().len();
        self.waiting_operands.borrow_mut().push(WaitingOperand {
            frames,
            outlived: false,
        });
        build();
        self.waiting_operands
            .borrow_mut()
            .pop()
            .is_some_and(|waiting| waiting.outlived)
    }

    fn open_frame(&self, scope: ScopeId) {
        self.temporary_frames.borrow_mut().push(TemporaryFrame {
            scope,
            holders: Vec::new(),
        });
    }

    fn close_frame(&self) -> Vec<Holder> {
        self.temporary_frames
            .borrow_mut()
            .pop()
            .map(|frame| frame.holders)
            .unwrap_or_default()
    }

    /// `body`, followed however it ends by the drops of `holders`, last made first.
    pub(in crate::codegen::typescript) fn push_dropping(
        &self,
        holders: Vec<Holder>,
        body: Vec<Statement<'a>>,
    ) {
        let js = &self.js;
        if holders.is_empty() {
            for statement in body {
                self.push(statement);
            }
            return;
        }
        for holder in &holders {
            let ty = js.ty_union(vec![self.compile_type(&holder.ty), js.ty_undefined()]);
            self.push(js.let_decl(&holder.name, Some(ty), None, false));
        }
        let finalizer = holders
            .iter()
            .rev()
            .filter_map(|holder| {
                let drop = self.drop_statement(&holder.ty, js.ident(&holder.name), holder.span)?;
                let held = js.binary(
                    js.ident(&holder.name),
                    BinaryOperator::StrictInequality,
                    js.undefined(),
                );
                Some(js.if_stmt(held, vec![drop], None))
            })
            .collect();
        self.push(js.try_finally(body, finalizer));
    }
}
