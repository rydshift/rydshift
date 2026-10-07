use super::JsCodegen;
use crate::codegen::Codegen;
use crate::semantic::{ResolvedExpression, ResolvedUnaryOp};
use oxc_ast::ast::{Expression, UnaryOperator};
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_unary_op(
        &self,
        op: &ResolvedUnaryOp,
        operand: &ResolvedExpression,
    ) -> Expression<'a> {
        let unary_op = match op {
            ResolvedUnaryOp::Neg => UnaryOperator::UnaryNegation,
            ResolvedUnaryOp::Not => UnaryOperator::LogicalNot,
        };

        Expression::new_unary_expression(SPAN, unary_op, self.compile_expr(operand), self)
    }
}
