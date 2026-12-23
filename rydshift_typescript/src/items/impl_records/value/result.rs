//! What a member of an impl's record gives, of what the impl's method does.

use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::item::Function;
use rydshift_ir::types::Type;

use crate::TsCodegen;
use crate::expressions::addressed::signatures::Slot;
use crate::runtime::javascript::ReferenceField;

impl<'a> TsCodegen<'_, 'a> {
    /// What the member calling `function` as `call` gives, with its type: the standard library
    /// reads the value of a part the method lends as its `Ref`.
    pub(super) fn member_result(
        &self,
        function: &Function,
        call: JsExpression<'a>,
    ) -> (JsExpression<'a>, TSType<'a>) {
        let output = &function.output;
        match output {
            Type::Reference {
                mutable: false,
                pointee,
            } if self.addressed_reference(output) => {
                if self.lends_standard_part(function) {
                    let value = self.js.member(call, ReferenceField::Value.as_str());
                    (value, self.compile_type(pointee))
                } else if self.signature_ref(function, Slot::Output, output) {
                    (call, self.compile_type(output))
                } else {
                    (call, self.compile_type(pointee))
                }
            }
            _ => (call, self.compile_type(output)),
        }
    }
}
