//! Left-to-right operand evaluation.

use oxc_ast::ast::{Expression as JsExpression, Statement};

use super::super::TsCodegen;
use super::properties::{is_constant, is_total, is_total_statement};
use crate::codegen::traits::Codegen;
use crate::ir::expression::Expression;

impl<'a> TsCodegen<'_, 'a> {
    /// The values of several operands, evaluated left to right. An operand that owns a value
    /// with drop glue has it dropped when a later operand panics or leaves the function.
    pub fn operands(&self, expressions: &[&Expression]) -> Vec<JsExpression<'a>> {
        let mut values: Vec<JsExpression<'a>> = Vec::new();
        for (position, expression) in expressions.iter().enumerate() {
            let mut value = None;
            let statements = self.collect(|| value = Some(self.compile_expr(expression)));
            self.emit_between(expressions, &mut values, statements);
            let value = match value {
                Some(value) => value,
                None => self.rejected(expression.span, "rydshift: operand value is missing"),
            };
            let later = expressions
                .get(position.saturating_add(1)..)
                .unwrap_or_default();
            if later.is_empty() || !self.holds_droppable(expression) {
                values.push(value);
                continue;
            }
            let mut later_values = Vec::new();
            let mut later_statements = Vec::new();
            let outlived = self.while_operand_waits(|| {
                later_statements = self.collect(|| later_values = self.operands(later));
            });
            let complete = later_statements.iter().all(is_total_statement)
                && later_values.iter().all(is_total);
            if !complete && outlived {
                self.error(
                    expression.span,
                    "rydshift: a later operand makes a temporary that outlives this value, and the order of their drops on a panic is not generated yet",
                );
            }
            if complete {
                values.push(value);
                self.emit_between(expressions, &mut values, later_statements);
                values.append(&mut later_values);
            } else {
                self.hold(expressions, &mut values);
                let held = self.spill("held", value, &expression.ty);
                values.push(self.js.ident(&held));
                values.extend(self.guarded(
                    expression,
                    &held,
                    later,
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
        expressions: &[&Expression],
        values: &mut [JsExpression<'a>],
        statements: Vec<Statement<'a>>,
    ) {
        if statements.is_empty() {
            return;
        }
        self.hold(expressions, values);
        for statement in statements {
            self.push(statement);
        }
    }

    fn hold(&self, expressions: &[&Expression], values: &mut [JsExpression<'a>]) {
        for (earlier, held) in expressions.iter().zip(values.iter_mut()) {
            if !is_constant(held) {
                let taken = std::mem::replace(held, self.js.null());
                *held = self.js.ident(&self.spill("s", taken, &earlier.ty));
            }
        }
    }

    /// Runs the later operands inside a `try` whose `finally` drops `held` unless they all
    /// completed, and returns their values.
    fn guarded(
        &self,
        owner: &Expression,
        held: &str,
        later: &[&Expression],
        values: Vec<JsExpression<'a>>,
        statements: Vec<Statement<'a>>,
    ) -> Vec<JsExpression<'a>> {
        let js = &self.js;
        let Some(drop) = self.drop_statement(&owner.ty, js.ident(held), owner.span) else {
            for statement in statements {
                self.push(statement);
            }
            return values;
        };
        let flag = self.temp("live");
        self.push(js.let_decl(&flag, None, Some(js.bool(true)), false));
        let mut body = statements;
        let mut results = Vec::with_capacity(values.len());
        for (expression, value) in later.iter().zip(values) {
            if is_constant(&value) {
                results.push(value);
                continue;
            }
            let slot = self.temp("s");
            self.push(js.let_decl(&slot, Some(self.compile_type(&expression.ty)), None, false));
            body.push(js.expr_stmt(js.assign(js.target_ident(&slot), value)));
            results.push(js.ident(&slot));
        }
        body.push(js.expr_stmt(js.assign(js.target_ident(&flag), js.bool(false))));
        let finalizer = vec![js.if_stmt(js.ident(&flag), vec![drop], None)];
        self.push(js.try_finally(body, finalizer));
        results
    }
}
