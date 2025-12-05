use super::TsCodegen;
use crate::semantic::ResolvedExpression;
use swc_core::common::DUMMY_SP;
use swc_core::ecma::ast::{CondExpr, Expr};

impl<'a, 'id> TsCodegen<'a, 'id> {
    pub(crate) fn compile_if_expr(
        &self,
        condition: &ResolvedExpression<'id>,
        then_block: &crate::semantic::ResolvedBlock<'id>,
        else_block: Option<&crate::semantic::ResolvedBlock<'id>>,
    ) -> Expr {
        let cond = Box::new(self.compile_expr(condition));
        let cons = Box::new(self.compile_block_value(then_block));
        let alt = if let Some(else_b) = else_block {
            Box::new(self.compile_block_value(else_b))
        } else {
            Box::new(self.undefined_expr())
        };

        Expr::Cond(CondExpr {
            span: DUMMY_SP,
            test: cond,
            cons,
            alt,
        })
    }
}
