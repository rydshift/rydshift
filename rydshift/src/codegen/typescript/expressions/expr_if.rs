use super::TsCodegen;
use crate::codegen::Codegen;
use crate::semantic::ResolvedExpression;
use swc_core::common::DUMMY_SP;
use swc_core::ecma::ast::{CondExpr, Expr};

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_if_expr(
        &self,
        condition: &ResolvedExpression,
        then_block: &crate::semantic::ResolvedBlock,
        else_block: Option<&crate::semantic::ResolvedBlock>,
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
