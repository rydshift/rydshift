//! Range construction.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::{RangeMethod, RuntimeValue};

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn range(&self, start: &Expression, end: &Expression) -> JsExpression<'a> {
        let arguments = [start, end];
        let values = self.operands(&arguments);
        let method = match start.ty.peel_references() {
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
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Std(_, _) => RangeMethod::Bounds,
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Range, method.as_str()),
            values,
        )
    }
}
