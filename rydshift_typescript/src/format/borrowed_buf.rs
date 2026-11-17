//! A call of a method of `BorrowedBuf` or `BorrowedCursor`: the runtime's function of the same
//! name, with each count as the program holds a `usize`.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::borrowed_buf::BorrowedBufFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn borrowed_buf_call(
        &self,
        function: BorrowedBufFunction,
        arguments: &[&Expression],
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let mut values: Vec<JsExpression<'a>> = values.collect();
        let (namespace, member, counts) = match function {
            BorrowedBufFunction::Capacity => (RuntimeValue::BorrowedBuf, "capacity", true),
            BorrowedBufFunction::Len => (RuntimeValue::BorrowedBuf, "len", true),
            BorrowedBufFunction::IsInit => (RuntimeValue::BorrowedBuf, "isInit", false),
            BorrowedBufFunction::Filled
            | BorrowedBufFunction::FilledMut
            | BorrowedBufFunction::IntoFilled
            | BorrowedBufFunction::IntoFilledMut => (RuntimeValue::BorrowedBuf, "filled", false),
            BorrowedBufFunction::Unfilled => (RuntimeValue::BorrowedBuf, "unfilled", false),
            BorrowedBufFunction::Clear => (RuntimeValue::BorrowedBuf, "clear", false),
            BorrowedBufFunction::SetInit => (RuntimeValue::BorrowedBuf, "setInit", false),
            BorrowedBufFunction::CursorReborrow => {
                (RuntimeValue::BorrowedCursor, "reborrow", false)
            }
            BorrowedBufFunction::CursorCapacity => {
                (RuntimeValue::BorrowedCursor, "capacity", true)
            }
            BorrowedBufFunction::CursorWritten => (RuntimeValue::BorrowedCursor, "written", true),
            BorrowedBufFunction::CursorIsInit => (RuntimeValue::BorrowedCursor, "isInit", false),
            BorrowedBufFunction::CursorSetInit => (RuntimeValue::BorrowedCursor, "setInit", false),
            BorrowedBufFunction::CursorAsMut => (RuntimeValue::BorrowedCursor, "asMut", false),
            BorrowedBufFunction::CursorAppend => (RuntimeValue::BorrowedCursor, "append", false),
            BorrowedBufFunction::CursorWithUnfilledBuf => {
                (RuntimeValue::BorrowedCursor, "withUnfilledBuf", false)
            }
            // How many more are filled, which the runtime counts as a number.
            BorrowedBufFunction::CursorAdvance | BorrowedBufFunction::CursorAdvanceChecked => {
                if let Some(count) = values.pop() {
                    values.push(self.runtime_index(count, &Type::Int(IntType::Usize)));
                }
                let member = if function == BorrowedBufFunction::CursorAdvance {
                    "advance"
                } else {
                    "advanceChecked"
                };
                (RuntimeValue::BorrowedCursor, member, false)
            }
            // Each element not known to be initialized is made its default.
            BorrowedBufFunction::CursorEnsureInit => {
                let element = arguments.first().and_then(|cursor| {
                    if let Type::Std(StdType::BorrowedCursor, held) = cursor.ty.peel_references() {
                        held.first()
                    } else {
                        None
                    }
                });
                let Some(element) = element else {
                    return self.rejected(span, "rydshift: a cursor of no element type");
                };
                values.push(self.js.arrow_expr(Vec::new(), self.default_value(element, span)));
                (RuntimeValue::BorrowedCursor, "ensureInit", false)
            }
        };
        let called = self
            .js
            .call(self.runtime_member(namespace, member), values);
        if counts {
            return self.runtime_index_held(called);
        }
        called
    }
}
