//! `target op= value`.

use rydshift_ir::expression::Expression;
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::Type;

use super::Lowering;
use crate::swift::Statement;

impl<'ir> Lowering<'ir, '_> {
    /// `target op= value`: `value` first, then the place it combines into.
    pub(crate) fn compound_assign(
        &mut self,
        op: BinaryOp,
        target: &'ir Expression,
        value: &'ir Expression,
        caller: Option<CallerLocation>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let value = self.value(value, out)?;
        let value = if self.settled(&value) {
            value
        } else {
            self.spill(value, out)
        };
        let place = self.place(target, out)?;
        // `String += &str` pushes the text onto the string, which changes in place and panics as
        // a growth past `isize::MAX` bytes does.
        if op == BinaryOp::Add && matches!(target.ty, Type::Std(StdType::String, _)) {
            out.push(Statement::Expression(
                place.member("pushStr").call(vec![value]).tried(),
            ));
            return Some(());
        }
        let combined = self.combine(op, place.clone(), value, &target.ty, caller, span)?;
        out.push(Statement::Assign {
            target: place,
            value: combined,
        });
        Some(())
    }
}
