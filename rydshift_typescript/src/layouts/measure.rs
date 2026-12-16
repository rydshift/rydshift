//! The measure of a value of an unsized type generic code is handed the layout of: the runtime's
//! function of the value that reaches its unsized part by the keys of the fields around it.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::layout::measure::{TailStep, UnsizedMeasure, UnsizedTail};
use rydshift_ir::symbol::SpanId;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::std_field_member;

impl<'a> TsCodegen<'_, 'a> {
    /// `Layouts.measuring` of `measure`.
    pub(super) fn unsized_measure(
        &self,
        measure: &UnsizedMeasure,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let mut steps = Vec::new();
        for step in &measure.steps {
            steps.push(match step {
                TailStep::Field { symbol, field } => {
                    let Some(key) = self.naming.fields.get(&(*symbol, 0, *field)) else {
                        self.error(span, "rydshift: a measured struct's field has no name");
                        return None;
                    };
                    js.string(key)
                }
                TailStep::Tuple(index) => js.number(crate::index_number(*index)),
                TailStep::Std(field) => match std_field_member(*field) {
                    Some(member) => js.string(member),
                    None => js.null(),
                },
            });
        }
        let mut prefixes = Vec::new();
        for prefix in &measure.prefixes {
            prefixes.push(js.array([
                self.layout_number(prefix.offset, span)?,
                self.layout_number(prefix.align, span)?,
                self.layout_number(prefix.packed, span)?,
            ]));
        }
        let tail = match &measure.tail {
            UnsizedTail::Object => js.string("object"),
            UnsizedTail::Text => js.string("text"),
            UnsizedTail::Bytes => js.string("bytes"),
            UnsizedTail::Slice(element) => js.object(self.memory_fields(element, span)?),
        };
        Some(js.call(
            self.runtime_member(RuntimeValue::Layouts, "measuring"),
            [js.array(steps), js.array(prefixes), tail],
        ))
    }
}
