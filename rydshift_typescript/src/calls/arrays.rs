//! What makes an array, and calls whose effect nothing observes.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::expressions::properties::is_inert;
use super::super::runtime::RuntimeValue;
use super::super::runtime::vec::VecMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// `array::from_fn`: the runtime's, at the length the array's type gives, with the drop of
    /// the elements made where a call of `make` panics.
    pub(crate) fn array_from_fn(
        &self,
        values: Vec<JsExpression<'a>>,
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let Type::Array { element, length } = output else {
            return self.rejected(span, "rydshift: `array::from_fn` making what is no array");
        };
        let Some(count) = self.array_length(length, span) else {
            return self.js.undefined();
        };
        let Some(make) = values.into_iter().next() else {
            return self.rejected(span, "rydshift: `array::from_fn` without its closure");
        };
        // The closure takes the index as the runtime holds a `usize`, which the call's integer
        // sites make it convert.
        let mut handed = vec![count, make];
        handed.extend(self.drop_function(element));
        js.call(
            self.runtime_member(RuntimeValue::Vec, VecMethod::FromFn.as_str()),
            handed,
        )
    }

    /// A call whose effect nothing observes: what it is handed is still evaluated.
    pub(super) fn unobserved(&self, values: Vec<JsExpression<'a>>) -> JsExpression<'a> {
        for value in values {
            if !is_inert(&value) {
                self.push(self.js.expr_stmt(value));
            }
        }
        self.js.undefined()
    }
}
