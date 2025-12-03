use super::TsCodegen;
use crate::semantic::{ResolvedExpression, ResolvedUnaryOp};
use swc_common::DUMMY_SP;
use swc_ecma_ast::{Expr, ParenExpr, UnaryExpr, UnaryOp};

impl<'a, 'id> TsCodegen<'a, 'id> {
    pub(crate) fn compile_unary_op(
        &self,
        op: &ResolvedUnaryOp,
        operand: &ResolvedExpression<'id>,
    ) -> Expr {
        // Wrap operand in parentheses
        let operand_expr = Box::new(Expr::Paren(ParenExpr {
            span: DUMMY_SP,
            expr: Box::new(self.compile_expr(operand)),
        }));

        let unary_op = match op {
            ResolvedUnaryOp::Neg => UnaryOp::Minus,
            ResolvedUnaryOp::Not => UnaryOp::Bang,
        };

        Expr::Unary(UnaryExpr {
            span: DUMMY_SP,
            op: unary_op,
            arg: operand_expr,
        })
    }
}
