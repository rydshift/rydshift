//! Range construction.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::scalars::RangeMethod;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn range(&self, start: &Expression, end: &Expression) -> JsExpression<'a> {
        let arguments = [start, end];
        let values = self.operands(&arguments);
        self.range_of(&start.ty, values)
    }

    /// `start..end` of the values `values`, of the type `element`.
    pub(crate) fn range_of(
        &self,
        element: &Type,
        values: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let method = match element.peel_references() {
            Type::Char => RangeMethod::Chars,
            Type::Int(_) => RangeMethod::New,
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Str
            | Type::Float(_)
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Std(_, _) => RangeMethod::Bounds,
        };
        let type_arguments = if method == RangeMethod::Chars {
            Vec::new()
        } else {
            vec![self.compile_type(element)]
        };
        self.js.call_typed(
            self.runtime_member(RuntimeValue::Range, method.as_str()),
            type_arguments,
            values,
        )
    }
}
