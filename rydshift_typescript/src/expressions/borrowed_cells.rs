//! `ptr::eq` of two pointers, each made at the call of a shared borrow of a `Cell`: both borrows
//! are live as they are compared, and a shared borrow of a cell is the runtime's object in its
//! place, which nothing replaces while it is borrowed. They are the same pointer where they are
//! the same object, as no place of another holds it.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::access::without_copy;

impl<'a> TsCodegen<'_, 'a> {
    /// The comparison of `arguments`, where each is a pointer made of a shared borrow of a cell.
    pub(crate) fn borrowed_cells_eq(&self, arguments: &[&Expression]) -> Option<JsExpression<'a>> {
        let [left, right] = arguments else {
            return None;
        };
        let (left, right) = (borrowed_cell(left)?, borrowed_cell(right)?);
        let mut values = self.operands(&[left, right]).into_iter();
        let (left, right) = (values.next()?, values.next()?);
        Some(self.js.binary(left, BinaryOperator::StrictEquality, right))
    }
}

/// The shared borrow of a cell `pointer` is made of, where it is made of one.
fn borrowed_cell(pointer: &Expression) -> Option<&Expression> {
    let ExpressionKind::Coerce {
        kind: CoercionKind::ReferencePointer { .. },
        operand,
    } = &without_copy(pointer).kind
    else {
        return None;
    };
    matches!(
        &operand.ty,
        Type::Reference { mutable: false, pointee }
            if matches!(pointee.as_ref(), Type::Std(StdType::Cell, _))
    )
    .then_some(operand.as_ref())
}
