//! Statements: where the value of an expression goes, and the statement lists it is built in.

use std::collections::HashMap;

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::body::{Block, MoveSite, Statement as IrStatement};
use rydshift_ir::expression::{Expression, ExpressionKind, LoopSource};
use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::symbol::LocalId;
use rydshift_ir::types::Type;

use super::TsCodegen;
use super::drops::DropFlagState;
use super::expressions::properties::is_inert;
use super::names::value_case;
use rydshift_ir::places::Keeping;

/// Where the value of an expression goes.
#[derive(Clone)]
pub enum Dest {
    /// Nowhere: the expression is evaluated for its effects.
    Discard,
    /// Into a variable that is already declared.
    Assign(String),
    /// Out of the function.
    Return,
    /// Into a variable that is already declared, as the `Ref` of an addressed reference kept
    /// where the `Keeping` says (`expressions/addressed.rs`).
    Addressed(String, Keeping),
}

impl<'a> TsCodegen<'_, 'a> {
    pub fn push(&self, statement: Statement<'a>) {
        if let Some(sink) = self.sinks.borrow_mut().last_mut() {
            sink.push(statement);
        }
    }

    /// The statements `build` emits, gathered instead of going to the enclosing list.
    pub fn collect(&self, build: impl FnOnce()) -> Vec<Statement<'a>> {
        self.sinks.borrow_mut().push(Vec::new());
        self.shared_records.borrow_mut().push(HashMap::new());
        build();
        self.shared_records.borrow_mut().pop();
        self.sinks.borrow_mut().pop().unwrap_or_default()
    }

    /// A name for a compiler temporary: `hint`, or `hint` with a number where that is taken.
    pub fn temp(&self, hint: &str) -> String {
        self.names.borrow_mut().fresh(hint)
    }

    /// Declares a constant temporary holding `value` and returns its name.
    pub fn spill(&self, hint: &str, value: JsExpression<'a>, ty: &Type) -> String {
        let name = self.temp(hint);
        let declaration = self
            .js
            .let_decl(&name, Some(self.compile_type(ty)), Some(value), true);
        self.push(declaration);
        name
    }

    /// Spills `value` into a fresh constant whose type TypeScript infers from it.
    pub fn spill_inferred(&self, hint: &str, value: JsExpression<'a>) -> String {
        let name = self.temp(hint);
        self.push(self.js.let_decl(&name, None, Some(value), true));
        name
    }

    /// Binds a local to a fresh output name.
    pub fn bind_local(&self, local: LocalId, wanted: &str) -> String {
        let name = self.names.borrow_mut().fresh(wanted);
        self.locals.borrow_mut().insert(local, name.clone());
        name
    }

    pub fn local_name(&self, local: LocalId) -> Option<String> {
        self.locals.borrow().get(&local).cloned()
    }

    /// Delivers an already-compiled value to `dest`.
    pub(crate) fn deliver(&self, dest: &Dest, value: JsExpression<'a>, ty: &Type) {
        let js = &self.js;
        match dest {
            // What never ends is returned: TypeScript sees no path past it, which it does not see
            // past a call of `never` in every `try` with a `finally`.
            Dest::Discard if matches!(ty, Type::Never) && !is_inert(&value) => {
                self.push(js.ret(Some(value)));
            }
            Dest::Discard => {
                if !is_inert(&value) {
                    self.push(js.expr_stmt(value));
                }
            }
            Dest::Assign(name) | Dest::Addressed(name, _) => {
                self.push(js.expr_stmt(js.assign(js.target_ident(name), value)));
            }
            Dest::Return => {
                let statement = if matches!(ty, Type::Unit | Type::Never) && is_inert(&value) {
                    js.ret(None)
                } else {
                    js.ret(Some(value))
                };
                self.push(statement);
            }
        }
    }

    /// Compiles `expression` and delivers its value to `dest`, turning control flow that
    /// produces a value into statements.
    pub fn expression_into(&self, expression: &Expression, dest: &Dest) {
        match &expression.kind {
            ExpressionKind::Block(block) => self.block_into(block, dest, &expression.ty),
            ExpressionKind::Scope { scope, value } => self.scoped_into(*scope, value, dest),
            ExpressionKind::If {
                scope: Some(scope),
                condition,
                then,
                otherwise,
            } => self.if_scoped_into(*scope, condition, then, otherwise.as_deref(), dest),
            ExpressionKind::If {
                scope: None,
                condition,
                then,
                otherwise,
            } => {
                let test = self.compile_expr(condition);
                let then_body = self.collect(|| {
                    self.mark_moved_parts(MoveSite::Matched(then.span));
                    self.expression_into(then, dest);
                });
                let then_body =
                    self.wrap_local_drops(&self.condition_drop_locals(condition), then_body);
                let else_body = otherwise
                    .as_deref()
                    .map(|otherwise| self.collect(|| self.expression_into(otherwise, dest)));
                self.push(self.js.if_stmt(test, then_body, else_body));
            }
            ExpressionKind::Match { scrutinee, arms } => {
                self.match_into(scrutinee, arms, dest);
            }
            ExpressionKind::For {
                id,
                item,
                iterable,
                body,
                iterator,
            } => {
                self.for_loop(
                    *id,
                    item,
                    (iterable, expression.span),
                    body,
                    iterator.as_deref(),
                );
                if !matches!(dest, Dest::Discard) {
                    self.deliver(dest, self.js.undefined(), &Type::Unit);
                }
            }
            ExpressionKind::Loop {
                id,
                body,
                source: LoopSource::Await,
            } if let Some((poll, resume)) = Self::awaited(*id, body) => {
                self.await_into(poll, resume, expression, dest);
            }
            ExpressionKind::Loop { id, body, .. } => {
                let label = self.temp("loop");
                self.break_targets
                    .borrow_mut()
                    .insert(*id, (label.clone(), dest.clone()));
                let statements = self.collect(|| self.expression_into(body, &Dest::Discard));
                self.break_targets.borrow_mut().remove(id);
                let loop_statement = self.js.while_stmt(self.js.bool(true), statements);
                self.push(self.js.labeled(&label, loop_statement));
            }
            ExpressionKind::Labelled { id, body } => {
                let label = self.temp("block");
                self.break_targets
                    .borrow_mut()
                    .insert(*id, (label.clone(), dest.clone()));
                let statements = self.collect(|| self.expression_into(body, dest));
                self.break_targets.borrow_mut().remove(id);
                self.push(self.js.labeled(&label, self.js.block(statements)));
            }
            ExpressionKind::Break { target, value } => {
                let Some((label, target_dest)) = self.break_targets.borrow().get(target).cloned()
                else {
                    self.error(expression.span, "rydshift: break target is not active");
                    return;
                };
                if let Some(value) = value {
                    self.expression_into(value, &target_dest);
                }
                self.push(self.js.break_stmt(Some(&label)));
            }
            ExpressionKind::Continue { target } => {
                let Some((label, _)) = self.break_targets.borrow().get(target).cloned() else {
                    self.error(expression.span, "rydshift: continue target is not active");
                    return;
                };
                self.push(self.js.continue_stmt(Some(&label)));
            }
            ExpressionKind::Return(value) => match value {
                Some(value) => self.expression_into(value, &Dest::Return),
                None => self.push(self.js.ret(None)),
            },
            ExpressionKind::Literal(_)
            | ExpressionKind::Computed { .. }
            | ExpressionKind::Local(_)
            | ExpressionKind::Item(_)
            | ExpressionKind::Static(_)
            | ExpressionKind::StaticMut(_)
            | ExpressionKind::Function(_)
            | ExpressionKind::Constructor { .. }
            | ExpressionKind::Constant { .. }
            | ExpressionKind::TraitFunction { .. }
            | ExpressionKind::Unary { .. }
            | ExpressionKind::Cast(_)
            | ExpressionKind::Coerce { .. }
            | ExpressionKind::Copy { .. }
            | ExpressionKind::Binary { .. }
            | ExpressionKind::Logical { .. }
            | ExpressionKind::Let { .. }
            | ExpressionKind::Call { .. }
            | ExpressionKind::CallValue { .. }
            | ExpressionKind::Closure { .. }
            | ExpressionKind::Yield(_)
            | ExpressionKind::Temporary { .. }
            | ExpressionKind::Try { .. }
            | ExpressionKind::Assign { .. }
            | ExpressionKind::AssignOp { .. }
            | ExpressionKind::Borrow { .. }
            | ExpressionKind::Deref(_)
            | ExpressionKind::Tuple(_)
            | ExpressionKind::Array(_)
            | ExpressionKind::Repeat { .. }
            | ExpressionKind::Adt { .. }
            | ExpressionKind::StdAdt { .. }
            | ExpressionKind::Range { .. }
            | ExpressionKind::Index { .. }
            | ExpressionKind::TupleField { .. }
            | ExpressionKind::Field { .. }
            | ExpressionKind::StdField { .. }
            | ExpressionKind::FormatArguments { .. }
            | ExpressionKind::IntegerCrossing { .. } => {
                let value = match dest {
                    Dest::Addressed(_, keeping) => self.compile_addressed(expression, *keeping),
                    Dest::Return if self.returns_addressed.get() => {
                        self.compile_addressed(expression, Keeping::Elsewhere)
                    }
                    Dest::Discard | Dest::Assign(_) | Dest::Return => self.compile_expr(expression),
                };
                self.deliver(dest, value, &expression.ty);
            }
        }
    }

    pub(super) fn block_into(&self, block: &Block, dest: &Dest, ty: &Type) {
        self.block_rest(&block.statements, block.tail.as_deref(), dest, ty);
    }

    fn block_rest(
        &self,
        mut statements: &[IrStatement],
        tail: Option<&Expression>,
        dest: &Dest,
        ty: &Type,
    ) {
        while let Some((statement, rest)) = statements.split_first() {
            // A local that outlives this block is dropped by the scope it was handed to.
            let drop_locals: Vec<LocalId> = self
                .statement_drop_locals(statement)
                .into_iter()
                .filter(|local| {
                    self.body
                        .get()
                        .and_then(|body| body.local(*local))
                        .is_none_or(|declared| declared.extended.is_none())
                })
                .collect();
            let mut own = Vec::new();
            let extended = self.extended_temporaries(|| own = self.compile_statement(statement));
            if drop_locals.is_empty() && extended.is_empty() {
                for stmt in own {
                    self.push(stmt);
                }
                statements = rest;
                continue;
            }
            let remaining = self.collect(|| self.block_rest(rest, tail, dest, ty));
            // The statement stays beside what follows it, which sees its declarations.
            own.extend(self.wrap_local_drops(&drop_locals, remaining));
            self.push_dropping(extended, own);
            return;
        }
        match tail {
            Some(tail) => self.expression_into(tail, dest),
            None if matches!(ty, Type::Never) => {}
            None => self.deliver(dest, self.js.undefined(), &Type::Unit),
        }
    }

    pub(super) fn emit_ir_statement(&self, statement: &IrStatement) {
        match statement {
            IrStatement::Expression(expression) => {
                self.expression_into(expression, &Dest::Discard);
            }
            IrStatement::Let {
                pattern,
                initializer,
                otherwise: Some(otherwise),
            } => {
                let place = initializer
                    .as_ref()
                    .map(|value| self.matched_place(value, std::iter::once(pattern)));
                self.declare_pattern_bindings(pattern);
                let condition = match place {
                    Some(place) => self.pattern_place_condition(pattern, &place),
                    None => self.compile_pattern(pattern, self.js.undefined()),
                };
                let body = self.compile_block(otherwise);
                self.push(self.js.if_stmt(self.js.not(condition), body, None));
                if let Some(initializer) = initializer {
                    self.mark_moved_parts(MoveSite::Matched(initializer.span));
                }
            }
            IrStatement::Let {
                pattern,
                initializer,
                otherwise: None,
            } => match pattern {
                Pattern::Binding {
                    read: BindingRead::Mutable,
                    ..
                } => {
                    if let Some(initializer) = initializer {
                        self.bind_pattern_initializer(pattern, initializer);
                    } else {
                        self.declare_pattern_bindings(pattern);
                    }
                }
                Pattern::Binding { local, .. }
                    if self.keeps_template_arguments(*local, initializer.as_deref()) => {}
                Pattern::Binding { local, .. } => {
                    self.let_binding(*local, initializer.as_deref());
                    if let Some(initializer) = initializer {
                        self.keep_referent(*local, initializer);
                    }
                }
                Pattern::Wildcard
                | Pattern::Never
                | Pattern::Literal { .. }
                | Pattern::Range { .. } => {
                    if let Some(initializer) = initializer {
                        self.expression_into(initializer, &Dest::Discard);
                    }
                }
                Pattern::Or { .. }
                | Pattern::Tuple(_)
                | Pattern::Slice { .. }
                | Pattern::BindingAt { .. }
                | Pattern::Deref { .. }
                | Pattern::DerefCall { .. }
                | Pattern::Adt { .. }
                | Pattern::StdAdt { .. } => match initializer {
                    Some(initializer) => self.bind_pattern_initializer(pattern, initializer),
                    // `let (first, second);` declares each local it binds, given its value later.
                    None => self.declare_pattern_bindings(pattern),
                },
            },
        }
    }

    /// `let name: T = initializer;`. The initializer is compiled before the name exists, so it
    /// sees whatever the name shadows.
    fn let_binding(&self, local: LocalId, initializer: Option<&Expression>) {
        let Some(declared) = self.body.get().and_then(|body| body.local(local)) else {
            self.error_unplaced("rydshift: a `let` of a local its body does not declare");
            return;
        };
        let addressed = self.addressed_reference(&declared.ty);
        let value = initializer.map(|initializer| {
            if addressed {
                self.compile_addressed(initializer, Keeping::Local(local))
            } else {
                self.compile_expr(initializer)
            }
        });
        let flag_state = if value.is_some() {
            DropFlagState::Live
        } else {
            DropFlagState::Uninitialized
        };
        let constant = !declared.mutable && value.is_some();
        let name = self.bind_local(local, &value_case(&declared.name));
        // A `super let` local with drop glue is declared by the scope that drops it.
        if let Some(scope) = declared.extended
            && self.needs_drop(&declared.ty)
        {
            // Its part flags are declared with it; here they are only given their names.
            self.allocate_part_flags(local);
            // The statement around the block of the `let` is the one that keeps it.
            self.extended_local(local, &name, value, scope, 1);
            return;
        }
        let ty = match &declared.ty {
            Type::Reference { pointee, .. } if addressed => self.addressed_type(pointee),
            ty => self.compile_type(ty),
        };
        let declaration = self.js.let_decl(&name, Some(ty), value, constant);
        self.push(declaration);
        if let Some(flag) = self.register_drop_flag(local, flag_state) {
            self.push(flag);
        }
        for flag in self.register_part_flags(local) {
            self.push(flag);
        }
    }

    /// Compiles control flow that produces a value through a temporary, and returns the
    /// temporary.
    pub fn through_temporary(&self, expression: &Expression) -> JsExpression<'a> {
        if matches!(expression.ty, Type::Unit | Type::Never) {
            self.expression_into(expression, &Dest::Discard);
            return self.js.undefined();
        }
        let name = self.temp("v");
        let declaration =
            self.js
                .let_decl(&name, Some(self.compile_type(&expression.ty)), None, false);
        self.push(declaration);
        self.expression_into(expression, &Dest::Assign(name.clone()));
        self.js.ident(&name)
    }
}

/// Whether evaluating `expression` never ends with its value: it is of `!`, or what gives its
/// value is, through a block, a scope or a coercion.
pub(crate) fn diverges(expression: &Expression) -> bool {
    if matches!(expression.ty, Type::Never) {
        return true;
    }
    match &expression.kind {
        ExpressionKind::Block(block) => match &block.tail {
            Some(tail) => diverges(tail),
            None => matches!(
                block.statements.last(),
                Some(IrStatement::Expression(last)) if diverges(last)
            ),
        },
        ExpressionKind::Scope { value, .. } => diverges(value),
        ExpressionKind::Coerce { operand, .. } => diverges(operand),
        ExpressionKind::Literal(..)
        | ExpressionKind::Computed { .. }
        | ExpressionKind::Local(..)
        | ExpressionKind::Item(..)
        | ExpressionKind::Static(..)
        | ExpressionKind::StaticMut(..)
        | ExpressionKind::Function(..)
        | ExpressionKind::Constructor { .. }
        | ExpressionKind::Constant { .. }
        | ExpressionKind::TraitFunction { .. }
        | ExpressionKind::Unary { .. }
        | ExpressionKind::Cast(..)
        | ExpressionKind::Copy { .. }
        | ExpressionKind::Binary { .. }
        | ExpressionKind::Logical { .. }
        | ExpressionKind::Let { .. }
        | ExpressionKind::Call { .. }
        | ExpressionKind::CallValue { .. }
        | ExpressionKind::Closure { .. }
        | ExpressionKind::Yield(..)
        | ExpressionKind::Try { .. }
        | ExpressionKind::Temporary { .. }
        | ExpressionKind::If { .. }
        | ExpressionKind::Match { .. }
        | ExpressionKind::For { .. }
        | ExpressionKind::Loop { .. }
        | ExpressionKind::Labelled { .. }
        | ExpressionKind::Break { .. }
        | ExpressionKind::Continue { .. }
        | ExpressionKind::Assign { .. }
        | ExpressionKind::AssignOp { .. }
        | ExpressionKind::Return(..)
        | ExpressionKind::Borrow { .. }
        | ExpressionKind::Deref(..)
        | ExpressionKind::Tuple(..)
        | ExpressionKind::Array(..)
        | ExpressionKind::Repeat { .. }
        | ExpressionKind::Adt { .. }
        | ExpressionKind::StdAdt { .. }
        | ExpressionKind::Range { .. }
        | ExpressionKind::Index { .. }
        | ExpressionKind::TupleField { .. }
        | ExpressionKind::Field { .. }
        | ExpressionKind::StdField { .. }
        | ExpressionKind::FormatArguments { .. }
        | ExpressionKind::IntegerCrossing { .. } => false,
    }
}
