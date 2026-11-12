//! Calls through a resolved `Clone` implementation.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::symbol::{CallerLocation, SpanId};

use super::super::TsCodegen;
use super::super::runtime::trait_records::TraitMethod;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn clone_call(
        &self,
        impls: &[Proof],
        arguments: &[&Expression],
        caller: Option<CallerLocation>,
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
        if let Some(record) = proof.and_then(|bound| self.trait_record(bound, span)) {
            self.js.call(
                self.js.member(record, TraitMethod::Clone.as_str()),
                std::iter::once(value).chain(self.handed_caller(caller, span)),
            )
        } else {
            match self.clone_value(value, &argument.ty, proof, span) {
                Some(value) => value,
                None => self.rejected(span, "rydshift: Clone value is not generated"),
            }
        }
    }
}
