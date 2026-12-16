//! `*inner`, read: what a reference is the value of, as the runtime holds it.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::ReferenceField;
use super::access::without_copy;

impl<'a> TsCodegen<'_, 'a> {
    /// The value `inner`, a reference, refers to: read through the runtime where generic code
    /// may hold the value or its place, out of the place a mutable borrow holds, and otherwise
    /// the reference itself, which is the value.
    pub(super) fn dereferenced(&self, inner: &Expression) -> JsExpression<'a> {
        let reference = self.compile_expr(without_copy(inner));
        if self.generic_reference(&inner.ty) {
            return self.js.call(self.runtime(RuntimeValue::Deref), [reference]);
        }
        // A box that is a cell holds its value in the cell.
        if self.celled_box_type(&inner.ty) {
            return self.js.member(reference, ReferenceField::Value.as_str());
        }
        if let Type::Reference {
            mutable: true,
            pointee,
        } = &inner.ty
            && self.reference_is_boxed(pointee)
        {
            return self.js.member(reference, ReferenceField::Value.as_str());
        }
        reference
    }
}
