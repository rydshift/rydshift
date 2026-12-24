//! Raw pointers compared: by their addresses, and a pointer to a slice by where its elements lie
//! and then by its length.

use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::Lowering;
use super::operators::infix;
use crate::SwiftCodegen;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// `lhs op rhs` of two raw pointers to `pointee`, which Rust compares by their addresses: of a
    /// slice, by where its first element lies, which the elements' layout `layouts` hands says,
    /// and then by its length.
    pub(crate) fn pointer_comparison(
        &mut self,
        op: BinaryOp,
        (lhs, rhs): (&'ir Expression, &'ir Expression),
        (pointee, layouts): (&Type, Option<LayoutSite>),
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let kind = match pointee {
            Type::Slice(_) => self.module.elements_kind(pointee, layouts, 0, span)?,
            _ => {
                self.module.addressed(pointee, span)?;
                self.module.pointer_kind(pointee, Some(span))?
            }
        };
        let mut values = self.operands([lhs, rhs].into_iter(), out)?.into_iter();
        let (Some(left), Some(right)) = (values.next(), values.next()) else {
            self.module
                .error(span, "rydshift: an operator with other than two operands");
            return None;
        };
        let same = |module: &SwiftCodegen<'_>, left, right| match pointee {
            Type::Slice(_) => module.elements_same((left, right), pointee, layouts, span),
            _ => module.pointers_same((left, right), pointee, span),
        };
        let key = SwiftExpression::TypeName(kind).member("key");
        let keyed = |value| key.clone().call(vec![value]);
        let (operator, left, right) = match op {
            BinaryOp::Eq => return same(self.module, left, right),
            BinaryOp::Ne => {
                let same = same(self.module, left, right)?;
                return Some(SwiftExpression::Prefix {
                    operator: "!",
                    operand: Box::new(same),
                });
            }
            BinaryOp::Lt => ("<", keyed(left), keyed(right)),
            BinaryOp::Le => ("<=", keyed(left), keyed(right)),
            BinaryOp::Gt => (">", keyed(left), keyed(right)),
            BinaryOp::Ge => (">=", keyed(left), keyed(right)),
            BinaryOp::Add
            | BinaryOp::Sub
            | BinaryOp::Mul
            | BinaryOp::Div
            | BinaryOp::Rem
            | BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor
            | BinaryOp::Shl
            | BinaryOp::Shr => {
                self.module.error(
                    span,
                    "rydshift: rustc type-checked an arithmetic operator on raw pointers",
                );
                return None;
            }
        };
        Some(infix(operator, left, right))
    }
}
