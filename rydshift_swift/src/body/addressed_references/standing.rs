//! What stands for an expression lowered already, where lowering another reads it: a guard asked
//! once for a value and for where it lies, and a reference matched by what binds parts of it.

use rydshift_ir::expression::Expression;

use super::super::Lowering;
use crate::swift::Expression as SwiftExpression;

/// An expression lowered already.
pub(crate) struct Standing<'ir> {
    expression: &'ir Expression,
    /// It as it is stored: an addressed reference's `MutRef` or `MutSlice`.
    pub(crate) stored: SwiftExpression,
    /// It as it is read.
    pub(crate) value: SwiftExpression,
}

impl<'ir> Lowering<'ir, '_> {
    /// `expression` is `stored`, read as `value`, until `standing` is cut short of it.
    pub(crate) fn stand(
        &mut self,
        expression: &'ir Expression,
        stored: SwiftExpression,
        value: SwiftExpression,
    ) {
        self.standing.push(Standing {
            expression,
            stored,
            value,
        });
    }

    /// What stands for `expression`, where it was lowered already.
    pub(crate) fn standing_for(&self, expression: &Expression) -> Option<&Standing<'ir>> {
        self.standing
            .iter()
            .rev()
            .find(|standing| std::ptr::eq(standing.expression, expression))
    }
}
