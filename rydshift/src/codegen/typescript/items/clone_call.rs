//! Calls through a resolved `Clone` implementation.

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;

use super::super::TsCodegen;
use super::super::runtime::ordering::TraitMethod;
use crate::codegen::traits::Codegen;
use crate::ir::call::Proof;
use crate::ir::expression::Expression;
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn clone_call(
        &self,
        impls: &[Proof],
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
        mut values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let Some(argument) = arguments.first() else {
            return self.rejected(span, "rydshift: Clone call without an argument type");
        };
        let Some(value) = values.next() else {
            return self.rejected(span, "rydshift: Clone call without an argument value");
        };
        let proof = impls.first();
        let cloned = if let Some(record) = proof.and_then(|bound| self.trait_record(bound, span)) {
            self.js
                .call(self.js.member(record, TraitMethod::Clone.as_str()), [value])
        } else {
            match self.clone_value(value, &argument.ty, proof, span) {
                Some(value) => value,
                None => self.rejected(span, "rydshift: Clone value is not generated"),
            }
        };
        JsExpression::new_ts_as_expression(SPAN, cloned, self.compile_type(output), &self.js)
    }
}
