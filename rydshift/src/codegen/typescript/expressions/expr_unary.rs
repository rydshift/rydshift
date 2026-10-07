use super::TsCodegen;
use crate::codegen::Codegen;
use crate::semantic::{ResolvedExpression, ResolvedUnaryOp};
use oxc_ast::ast::{Expression, UnaryOperator};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_unary_op(
        &self,
        operator: &ResolvedUnaryOp,
        operand: &ResolvedExpression,
    ) -> Expression<'a> {
        let unary_operator = match operator {
            ResolvedUnaryOp::Neg => UnaryOperator::UnaryNegation,
            ResolvedUnaryOp::Not => UnaryOperator::LogicalNot,
        };
        Expression::new_unary_expression(SPAN, unary_operator, self.compile_expr(operand), self)
    }
}
