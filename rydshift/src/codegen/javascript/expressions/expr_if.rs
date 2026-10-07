use super::JsCodegen;
use crate::codegen::Codegen;
use crate::semantic::ResolvedExpression;
use oxc_ast::ast::Expression;
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_if_expr(
        &self,
        condition: &ResolvedExpression,
        then_block: &crate::semantic::ResolvedBlock,
        else_block: Option<&crate::semantic::ResolvedBlock>,
    ) -> Expression<'a> {
        Expression::new_conditional_expression(
            SPAN,
            self.compile_expr(condition),
            self.compile_block_value(then_block),
            else_block.map_or_else(
                || self.undefined_expr(),
                |block| self.compile_block_value(block),
            ),
            self,
        )
    }
}
