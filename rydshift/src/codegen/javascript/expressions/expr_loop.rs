use super::JsCodegen;
use oxc_ast::ast::{
    ArrowFunctionBody, Expression, FormalParameterKind, FormalParameters, Statement,
};
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_loop_expr(
        &self,
        block: &crate::semantic::ResolvedBlock,
    ) -> Expression<'a> {
        let body = Statement::new_while_statement(
            SPAN,
            Expression::new_boolean_literal(SPAN, true, self),
            Statement::new_block_statement(SPAN, self.compile_block(block), self),
            self,
        );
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
            ArrowFunctionBody::new_function_body(SPAN, [], [body], self),
            self,
        );
        Expression::new_call_expression(SPAN, arrow, None, [], false, self)
    }
}
