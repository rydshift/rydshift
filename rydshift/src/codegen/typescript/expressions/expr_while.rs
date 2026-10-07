use super::TsCodegen;
use crate::codegen::Codegen;
use crate::semantic::{ResolvedBlock, ResolvedExpression};
use oxc_ast::ast::{
    ArrowFunctionBody, Expression, FormalParameterKind, FormalParameters, Statement,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_while_expr(
        &self,
        condition: &ResolvedExpression,
        block: &ResolvedBlock,
    ) -> Expression<'a> {
        let while_statement = Statement::new_while_statement(
            SPAN,
            self.compile_expr(condition),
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
                ArrowFunctionBody::new_function_body(SPAN, [], [while_statement], self),
                self,
            ),
            None,
            [],
            false,
            self,
        )
    }
}
