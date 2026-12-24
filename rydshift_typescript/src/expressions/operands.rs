//! Left-to-right operand evaluation.

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::properties::{is_constant, is_total, is_total_statement};
use rydshift_ir::places::Keeping;

impl<'a> TsCodegen<'_, 'a> {
    /// The values of several operands, evaluated left to right. An operand that owns a value
    /// with drop glue has it dropped when a later operand panics or leaves the function.
    pub fn operands(&self, expressions: &[&Expression]) -> Vec<JsExpression<'a>> {
        self.operands_keeping(expressions, &[])
    }

    /// The values of operands a value is made of, which holds each addressed reference among
    /// them as its `Ref` (`addressed`).
    pub fn held_operands(&self, expressions: &[&Expression]) -> Vec<JsExpression<'a>> {
        let kept: Vec<bool> = expressions
            .iter()
            .map(|expression| self.addressed_reference(&expression.ty))
            .collect();
        self.operands_keeping(expressions, &kept)
    }

    /// `expression` as a value is made of it: an addressed reference as its `Ref`.
    pub(crate) fn compile_held(&self, expression: &Expression) -> JsExpression<'a> {
        if self.addressed_reference(&expression.ty) {
            self.compile_addressed(expression, Keeping::Elsewhere)
        } else {
            self.compile_expr(expression)
        }
    }

    /// The same, where each operand `kept` marks is an addressed reference handed as its `Ref`
    /// (`addressed`).
    pub fn operands_keeping(
        &self,
        expressions: &[&Expression],
        kept: &[bool],
    ) -> Vec<JsExpression<'a>> {
        let mut values: Vec<JsExpression<'a>> = Vec::new();
        for (position, expression) in expressions.iter().enumerate() {
            let mut value = None;
            let compiled = || {
                if kept.get(position).copied().unwrap_or(false) {
                    self.compile_addressed(expression, Keeping::Elsewhere)
                } else {
                    self.fed_values(self.compile_expr(expression), expression)
                }
            };
            // A range of `usize` is the program's wherever it is written, as the runtime reads one
            // only through the narrowing of the program's (`runtime_index`).
            let statements = if usize_range(&expression.ty) {
                self.as_program(|| self.collect(|| value = Some(compiled())))
            } else {
                self.collect(|| value = Some(compiled()))
            };
            self.emit_between((expressions, kept), &mut values, statements);
            let value = match value {
                Some(value) => value,
                None => self.rejected(expression.span, "rydshift: operand value is missing"),
            };
            // A value of `!` is never made: what made it diverged, and what would take it is
            // never reached. It stands as the runtime's `unreachable`, which fits any type.
            let value = if matches!(expression.ty, Type::Never) {
                if !is_constant(&value) {
                    self.push(self.js.expr_stmt(value));
                }
                self.js
                    .call(self.runtime_member(RuntimeValue::Never, "unreachable"), [])
            } else {
                value
            };
            let later = expressions
                .get(position.saturating_add(1)..)
                .unwrap_or_default();
            if later.is_empty() || !self.holds_droppable(expression) {
                values.push(value);
                continue;
            }
            let mut later_values = Vec::new();
            let later_kept = kept.get(position.saturating_add(1)..).unwrap_or_default();
            let later_statements =
                self.collect(|| later_values = self.operands_keeping(later, later_kept));
            let complete = later_statements.iter().all(is_total_statement)
                && later_values.iter().all(is_total);
            if complete {
                values.push(value);
                self.emit_between((expressions, kept), &mut values, later_statements);
                values.append(&mut later_values);
            } else {
                self.hold((expressions, kept), &mut values);
                let held = self.as_value(expression, || self.spill("held", value, &expression.ty));
                values.push(self.js.ident(&held));
                values.extend(self.guarded(
                    expression,
                    &held,
                    (later, later_kept),
                    later_values,
                    later_statements,
                ));
            }
            return values;
        }
        values
    }

    /// Emits the statements of an operand, after holding the earlier values they could change.
    fn emit_between(
        &self,
        (expressions, kept): (&[&Expression], &[bool]),
        values: &mut [JsExpression<'a>],
        statements: Vec<Statement<'a>>,
    ) {
        if statements.is_empty() {
            return;
        }
        self.hold((expressions, kept), values);
        for statement in statements {
            self.push(statement);
        }
    }

    fn hold(
        &self,
        (expressions, kept): (&[&Expression], &[bool]),
        values: &mut [JsExpression<'a>],
    ) {
        for (position, (earlier, held)) in expressions.iter().zip(values.iter_mut()).enumerate() {
            if !is_constant(held) {
                let taken = std::mem::replace(held, self.js.null());
                // A value crossing into the runtime is held as the runtime holds it.
                *held = self.js.ident(&self.as_value(earlier, || {
                    // A value that crosses into the runtime is of the type its crossing makes,
                    // bounds or an iterator of what the runtime holds, which its own type
                    // does not say.
                    if matches!(earlier.kind, ExpressionKind::IntegerCrossing { .. }) {
                        self.spill_inferred("s", taken)
                    } else {
                        let kept = kept.get(position).copied().unwrap_or(false);
                        let ty = self.operand_type(earlier, kept);
                        self.typed_as_fed(earlier, || self.spill("s", taken, ty))
                    }
                }));
            }
        }
    }

    /// The type of what `operand` is held as: an addressed reference no `kept` marks is the value it
    /// refers to.
    fn operand_type<'operand>(&self, operand: &'operand Expression, kept: bool) -> &'operand Type {
        match &operand.ty {
            Type::Reference { pointee, .. } if !kept && self.addressed_reference(&operand.ty) => {
                pointee
            }
            ty => ty,
        }
    }

    /// The type of what `compile_expr` gives of an expression of type `ty`: an addressed reference
    /// as the value it refers to.
    pub(crate) fn read_type(&self, ty: &Type) -> oxc_ast::ast::TSType<'a> {
        match ty {
            Type::Reference { pointee, .. } if self.addressed_reference(ty) => {
                self.compile_type(pointee)
            }
            _ => self.compile_type(ty),
        }
    }

    /// Runs the later operands inside a `try` whose `finally` drops `held` unless they all
    /// completed, and returns their values.
    fn guarded(
        &self,
        owner: &Expression,
        held: &str,
        (later, kept): (&[&Expression], &[bool]),
        values: Vec<JsExpression<'a>>,
        statements: Vec<Statement<'a>>,
    ) -> Vec<JsExpression<'a>> {
        let js = &self.js;
        if !self.needs_drop(&owner.ty) {
            for statement in statements {
                self.push(statement);
            }
            return values;
        }
        let mut body = statements;
        let mut results = Vec::with_capacity(values.len());
        for (position, (expression, value)) in later.iter().zip(values).enumerate() {
            if is_constant(&value) {
                results.push(value);
                continue;
            }
            let slot = self.temp("s");
            let ty = self.as_value(expression, || {
                let kept = kept.get(position).copied().unwrap_or(false);
                let ty = self.operand_type(expression, kept);
                self.typed_as_fed(expression, || self.compile_type(ty))
            });
            self.push(js.let_decl(&slot, Some(ty), None, false));
            body.push(js.expr_stmt(js.assign(js.target_ident(&slot), value)));
            results.push(js.ident(&slot));
        }
        for statement in self.dropped_unless_completed(held, &owner.ty, body, Vec::new()) {
            self.push(statement);
        }
        results
    }
}

/// Whether `ty` is a range of `usize`, of any of the range types an index takes.
fn usize_range(ty: &Type) -> bool {
    matches!(
        ty.peel_references(),
        Type::Std(
            StdType::Range
                | StdType::RangeInclusive
                | StdType::RangeFrom
                | StdType::RangeTo
                | StdType::RangeToInclusive,
            parts,
        ) if parts.first() == Some(&Type::Int(IntType::Usize))
    )
}
