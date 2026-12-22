//! Pattern tests, bindings and match expressions.

mod bound;
mod condition;
mod derefs;
mod held;
mod helpers;
mod matches;
mod standard;

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::types::Type;

use super::TsCodegen;
use super::drops::DropFlagState;
use super::names::value_case;
use super::place::PatternPlace;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn bind_pattern_value(&self, pattern: &Pattern, scrutinee: &Expression) {
        let given = self.place_bound(scrutinee, std::iter::once(pattern));
        self.declare_pattern_bindings(pattern);
        let place = given.unwrap_or_else(|| {
            let name = self.temp("patternValue");
            // An addressed reference is matched as the `Ref` where it is one.
            let value = if self.holds_addressed(scrutinee) {
                self.expression(scrutinee)
            } else {
                self.compile_expr(scrutinee)
            };
            self.push(self.js.let_decl(&name, None, Some(value), true));
            PatternPlace::spilled(self, scrutinee, name)
        });
        let condition = self.pattern_place_condition(pattern, &place);
        if !matches!(&condition, JsExpression::BooleanLiteral(literal) if literal.value) {
            self.push(self.js.expr_stmt(condition));
        }
    }

    /// Binds `pattern` to what `initializer` gives. A pattern that only borrows or copies what
    /// it binds matches the initializer where it is, as a `match` does, so a borrow is of the
    /// place itself and not of a copy of it; one that moves out takes the value.
    pub(crate) fn bind_pattern_initializer(&self, pattern: &Pattern, initializer: &Expression) {
        if helpers::moves_out(pattern) {
            self.bind_pattern_value(pattern, initializer);
            return;
        }
        let place = self.matched_place(initializer, std::iter::once(pattern));
        self.declare_pattern_bindings(pattern);
        let condition = self.pattern_place_condition(pattern, &place);
        if !matches!(&condition, JsExpression::BooleanLiteral(literal) if literal.value) {
            self.push(self.js.expr_stmt(condition));
        }
    }

    pub(crate) fn declare_pattern_bindings(&self, pattern: &Pattern) {
        match pattern {
            Pattern::Wildcard => {}
            Pattern::Never => {}
            Pattern::Literal { .. } => {}
            Pattern::Range { .. } => {}
            Pattern::Or {
                alternatives: patterns,
                ..
            } => {
                if let Some(pattern) = patterns.first() {
                    self.declare_pattern_bindings(pattern);
                }
                for pattern in patterns.iter().skip(1) {
                    self.declare_deref_operands(pattern);
                }
            }
            Pattern::Binding { local, read } | Pattern::BindingAt { local, read, .. } => {
                let Some(declared) = self.body.get().and_then(|body| body.local(*local)) else {
                    return;
                };
                let name = self.bind_local(*local, &value_case(&declared.name));
                // A reference a pattern makes to a part of what it matches has no place the back
                // end names: it is held as the value.
                let ty = if let (BindingRead::Shared, Type::Reference { pointee, .. }) =
                    (read, &declared.ty)
                    && self.addressed_reference(&declared.ty)
                {
                    self.value_addressed(*local);
                    self.compile_type(pointee)
                } else {
                    self.compile_type(&declared.ty)
                };
                self.push(self.js.let_decl(&name, Some(ty), None, false));
                if let Some(flag) = self.register_drop_flag(*local, DropFlagState::Uninitialized) {
                    self.push(flag);
                }
                for flag in self.register_part_flags(*local) {
                    self.push(flag);
                }
            }
            // Dereference patterns are transparent until their mode is consumed.
            Pattern::Deref { pattern, .. } => self.declare_pattern_bindings(pattern),
            // The operand a deref pattern borrows the value into is declared with its bindings.
            Pattern::DerefCall {
                operand, pattern, ..
            } => {
                if let Some(declared) = self.body.get().and_then(|body| body.local(*operand)) {
                    let name = self.bind_local(*operand, &value_case(&declared.name));
                    self.push(self.js.let_decl(
                        &name,
                        Some(self.compile_type(&declared.ty)),
                        None,
                        false,
                    ));
                }
                self.declare_pattern_bindings(pattern);
            }
            Pattern::Tuple(fields)
            | Pattern::Adt { fields, .. }
            | Pattern::StdAdt { fields, .. } => {
                for (_, field) in fields {
                    self.declare_pattern_bindings(field);
                }
            }
            Pattern::Slice {
                kind: _,
                prefix,
                rest,
                suffix,
            } => {
                for pattern in prefix.iter().chain(suffix) {
                    self.declare_pattern_bindings(pattern);
                }
                if let Some(rest) = rest {
                    self.declare_pattern_bindings(&rest.pattern);
                }
            }
        }
    }

    /// Declares the private operands of deref patterns in later alternatives. User bindings
    /// are shared with the first alternative, but each deref call has an operand of its own.
    fn declare_deref_operands(&self, pattern: &Pattern) {
        match pattern {
            Pattern::DerefCall {
                operand, pattern, ..
            } => {
                if let Some(declared) = self.body.get().and_then(|body| body.local(*operand)) {
                    let name = self.bind_local(*operand, &value_case(&declared.name));
                    self.push(self.js.let_decl(
                        &name,
                        Some(self.compile_type(&declared.ty)),
                        None,
                        false,
                    ));
                }
                self.declare_deref_operands(pattern);
            }
            Pattern::Or { alternatives, .. } => {
                for alternative in alternatives {
                    self.declare_deref_operands(alternative);
                }
            }
            Pattern::Tuple(fields)
            | Pattern::Adt { fields, .. }
            | Pattern::StdAdt { fields, .. } => {
                for (_, field) in fields {
                    self.declare_deref_operands(field);
                }
            }
            Pattern::Slice {
                prefix,
                rest,
                suffix,
                ..
            } => {
                for nested in prefix
                    .iter()
                    .chain(rest.iter().map(|rest| rest.pattern.as_ref()))
                    .chain(suffix)
                {
                    self.declare_deref_operands(nested);
                }
            }
            Pattern::Deref { pattern, .. } | Pattern::BindingAt { pattern, .. } => {
                self.declare_deref_operands(pattern);
            }
            Pattern::Wildcard
            | Pattern::Never
            | Pattern::Binding { .. }
            | Pattern::Literal { .. }
            | Pattern::Range { .. } => {}
        }
    }
}
