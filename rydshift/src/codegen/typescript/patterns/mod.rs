//! Pattern tests, bindings and match expressions.

mod condition;
mod helpers;
mod matches;

use oxc_ast::ast::Expression as JsExpression;

use super::TsCodegen;
use super::drops::DropFlagState;
use super::names::value_case;
use super::place::PatternPlace;
use crate::codegen::traits::Codegen;
use crate::ir::pattern::Pattern;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn bind_pattern_value(&self, pattern: &Pattern, value: JsExpression<'a>) {
        self.declare_pattern_bindings(pattern);
        let name = self.temp("patternValue");
        self.push(self.js.let_decl(&name, None, Some(value), true));
        let condition = self.pattern_place_condition(pattern, &PatternPlace::Local(name));
        if !matches!(&condition, JsExpression::BooleanLiteral(literal) if literal.value) {
            self.push(self.js.expr_stmt(condition));
        }
    }

    pub(crate) fn declare_pattern_bindings(&self, pattern: &Pattern) {
        match pattern {
            Pattern::Wildcard => {}
            Pattern::Literal { .. } => {}
            Pattern::Range { .. } => {}
            Pattern::Or {
                alternatives: patterns,
                ..
            } => {
                if let Some(pattern) = patterns.first() {
                    self.declare_pattern_bindings(pattern);
                }
            }
            Pattern::Binding { local, .. } | Pattern::BindingAt { local, .. } => {
                let Some(declared) = self.body.get().and_then(|body| body.local(*local)) else {
                    return;
                };
                let name = self.bind_local(*local, &value_case(&declared.name));
                self.push(self.js.let_decl(
                    &name,
                    Some(self.compile_type(&declared.ty)),
                    None,
                    false,
                ));
                if let Some(flag) = self.register_drop_flag(*local, DropFlagState::Uninitialized) {
                    self.push(flag);
                }
                for flag in self.register_part_flags(*local) {
                    self.push(flag);
                }
            }
            // Dereference patterns are transparent until their mode is consumed.
            Pattern::Deref { pattern, .. } => self.declare_pattern_bindings(pattern),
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
}
