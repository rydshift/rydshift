use super::TsCodegen;
use crate::semantic::ResolvedBlock;
use oxc_ast::ast::{
    ArrowFunctionBody, Expression, FormalParameterKind, FormalParameters, Statement,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_loop_expr(&self, block: &ResolvedBlock) -> Expression<'a> {
        let loop_statement = Statement::new_while_statement(
            SPAN,
            Expression::new_boolean_literal(SPAN, true, self),
            Statement::new_block_statement(SPAN, self.compile_block(block), self),
            self,
        );
        Expression::new_call_expression(
            SPAN,
            Expression::new_arrow_function_expression(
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
                ArrowFunctionBody::new_function_body(SPAN, [], [loop_statement], self),
                self,
            ),
            None,
            [],
            false,
            self,
        )
    }
}
