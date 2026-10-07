use super::JsCodegen;
use crate::codegen::Codegen;
use oxc_ast::ast::{ArrowFunctionBody, Expression, FormalParameterKind, FormalParameters};
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_block_expr(
        &self,
        block: &crate::semantic::ResolvedBlock,
    ) -> Expression<'a> {
        if block.statements.is_empty()
            && let Some(tail) = &block.tail_expression
        {
            return self.compile_expr(tail);
        }

        let arrow = Expression::new_arrow_function_expression(
            SPAN,
            false,
            None,
            FormalParameters::boxed(
                SPAN,
                FormalParameterKind::ArrowFormalParameters,
                [],
                None,
                self,
            ),
            None,
            ArrowFunctionBody::new_function_body(SPAN, [], self.compile_block(block), self),
            self,
        );
        Expression::new_call_expression(SPAN, arrow, None, [], false, self)
    }
}
