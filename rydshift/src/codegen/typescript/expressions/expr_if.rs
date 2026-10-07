use super::TsCodegen;
use crate::codegen::Codegen;
use crate::semantic::{ResolvedBlock, ResolvedExpression};
use oxc_ast::ast::Expression;
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_if_expr(
        &self,
        condition: &ResolvedExpression,
        then_block: &ResolvedBlock,
        else_block: Option<&ResolvedBlock>,
    ) -> Expression<'a> {
        Expression::new_conditional_expression(
            SPAN,
            self.compile_expr(condition),
            self.compile_block_value(then_block),
            else_block.map_or_else(
                || self.undefined_expr(),
                |else_block| self.compile_block_value(else_block),
            ),
            self,
        )
    }
}
