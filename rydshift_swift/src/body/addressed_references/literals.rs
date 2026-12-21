//! Byte strings, which lie where rustc promotes them, and references to arrays of no place Swift
//! names, whose array type is addressed once a slice made of one is read.

use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::places::reborrowed;
use rydshift_ir::types::Type;

use super::super::Lowering;
use super::super::references::without_copy;
use crate::swift::Expression as SwiftExpression;

impl Lowering<'_, '_> {
    /// Where `operand`, a byte string, lies: in a static of the module's, as rustc promotes it.
    pub(crate) fn literal_address(&self, operand: &Expression) -> Option<SwiftExpression> {
        let literal = reborrowed(without_copy(operand));
        match &literal.kind {
            ExpressionKind::Literal(Literal::Bytes(bytes)) => {
                let size = u64::try_from(bytes.len()).ok()?;
                Some(self.module.promoted_place(literal.span, size))
            }
            _ => None,
        }
    }

    /// A slice `pointee` is made of what `operand`, a reference to an array Swift cannot name the
    /// place of, refers to: the array lies where its reference keeps it once it is addressed.
    pub(crate) fn reached_reference(&self, operand: &Expression, pointee: &Type) {
        let reference = reborrowed(without_copy(operand));
        if let Type::Reference { pointee: array, .. } = &reference.ty
            && matches!(**array, Type::Array { .. })
            && !self.module.addressed_pointee(array)
            && !matches!(
                reference.kind,
                ExpressionKind::Borrow { .. } | ExpressionKind::Literal(_)
            )
        {
            self.module
                .context
                .addresses
                .borrow_mut()
                .through(array.as_ref().clone(), pointee.clone());
        }
    }
}
