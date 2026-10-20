//! Temporaries: values held in place and dropped where their scope ends.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement};

use super::TsCodegen;
use crate::codegen::traits::Codegen;
use crate::codegen::typescript::body::Dest;
use crate::codegen::typescript::expressions::properties::is_inert;
use crate::ir::body::MoveSite;
use crate::ir::expression::{Expression, TemporaryScope};
use crate::ir::symbol::{LocalId, ScopeId, SpanId};
use crate::ir::types::Type;

/// What a scope drops at its end.
pub(in crate::codegen::typescript) enum Holder {
    /// A temporary, kept for its drop in a variable of its own.
    Temporary {
        name: String,
        ty: Type,
        span: SpanId,
    },
    /// A local that `super let` declares: it is declared ahead of the scope, with the flags
    /// that say what it still holds, and given its value where the `let` stands.
    Local(LocalId),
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
        local: LocalId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let compiled = self.compile_expr(value);
        if !self.needs_drop(&value.ty) {
            return compiled;
        }
        // A temporary a part of which moves out on its own is held by its local, which drops
        // what is left of it as a `super let` drops what is left of its own.
        let parts_move = self
            .body
            .get()
            .is_some_and(|body| !body.moved_parts(local).is_empty());
        if parts_move {
            let name = self.bind_local(local, "temporary");
            self.allocate_part_flags(local);
            self.extended_local(local, &name, Some(compiled), scope, 0);
            return js.ident(&name);
        }
        let name = self.spill("t", compiled, &value.ty);
        let holder = self.temp("tmp");
        self.push(js.expr_stmt(js.assign(js.target_ident(&holder), js.ident(&name))));
        let holder = Holder::Temporary {
            name: holder,
            ty: value.ty.clone(),
            span: value.span,
        };
        self.keep_for_drop(holder, scope, 0, &value.ty, value.span);
        js.ident(&name)
    }

    /// Hands `holder` to the scope that drops it. A holder for the rest of a block goes to the
    /// statement being compiled, or to the one `outward` statements around it.
    fn keep_for_drop(
        &self,
        holder: Holder,
        scope: TemporaryScope,
        outward: usize,
        ty: &Type,
        span: SpanId,
    ) {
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
            (TemporaryScope::Block, _) => {
                let mut statements = self.block_temporaries.borrow_mut();
                statements
                    .len()
                    .checked_sub(outward.saturating_add(1))
                    .and_then(|index| statements.get_mut(index))
                    .map(|holders| holders.push(holder))
            }
        };
        if held.is_none() {
            self.error(
                span,
                format!(
                    "rydshift: a value of type `{}` is dropped at the end of a scope that is not generated yet",
                    self.drop_type_name(ty)
                ),
            );
        }
    }

    /// Declares the local of a `super let`, or of a temporary a part of which moves out, which
    /// has drop glue, in the scope that drops it, and gives it `value` here. A holder for the
    /// rest of a block goes to the statement `outward` statements around the one compiled.
    pub(in crate::codegen::typescript) fn extended_local(
        &self,
        local: LocalId,
        name: &str,
        value: Option<JsExpression<'a>>,
        scope: TemporaryScope,
        outward: usize,
    ) {
        let js = &self.js;
        let Some(declared) = self.body.get().and_then(|body| body.local(local)) else {
            return;
        };
        // The flag is declared with the local, ahead of the scope, and starts unset.
        let flag = self.temp("live");
        self.drop_flags.borrow_mut().insert(local, flag.clone());
        self.keep_for_drop(
            Holder::Local(local),
            scope,
            outward,
            &declared.ty,
            declared.span,
        );
        if let Some(value) = value {
            self.push(js.expr_stmt(js.assign(js.target_ident(name), value)));
            self.push(js.expr_stmt(js.assign(js.target_ident(&flag), js.bool(true))));
        }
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

    /// The declarations of a `super let` local that its scope drops: the local, the flag that
    /// says it holds a value, and the flags of the parts that move out of it on their own.
    fn extended_local_declarations(&self, local: LocalId) -> Vec<Statement<'a>> {
        let js = &self.js;
        let Some(declared) = self.body.get().and_then(|body| body.local(local)) else {
            return Vec::new();
        };
        let mut declarations = Vec::new();
        if let Some(name) = self.local_name(local) {
            declarations.push(js.let_decl(
                &name,
                Some(self.compile_type(&declared.ty)),
                None,
                false,
            ));
        }
        if let Some(flag) = self.drop_flags.borrow().get(&local) {
            declarations.push(js.let_decl(flag, None, Some(js.bool(false)), false));
        }
        let mut parts: Vec<String> = self
            .part_flags
            .borrow()
            .iter()
            .filter(|((owner, _), _)| *owner == local)
            .map(|(_, flag)| flag.clone())
            .collect();
        parts.sort();
        declarations.extend(
            parts
                .iter()
                .map(|flag| js.let_decl(flag, None, Some(js.bool(false)), false)),
        );
        declarations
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
            match holder {
                Holder::Temporary { name, ty, .. } => {
                    let ty = js.ty_union(vec![self.compile_type(ty), js.ty_undefined()]);
                    self.push(js.let_decl(name, Some(ty), None, false));
                }
                Holder::Local(local) => {
                    for declaration in self.extended_local_declarations(*local) {
                        self.push(declaration);
                    }
                }
            }
        }
        let finalizer = holders
            .iter()
            .rev()
            .filter_map(|holder| match holder {
                Holder::Temporary { name, ty, span } => {
                    let drop = self.drop_statement(ty, js.ident(name), *span)?;
                    let held = js.binary(
                        js.ident(name),
                        BinaryOperator::StrictInequality,
                        js.undefined(),
                    );
                    Some(js.if_stmt(held, vec![drop], None))
                }
                Holder::Local(local) => self.local_drop(*local),
            })
            .collect();
        self.push(self.cleanup(body, finalizer));
    }
}
