use super::TsCodegen;
use crate::codegen::Codegen;
use crate::semantic::{ResolvedBlock, ResolvedExpression, ResolvedPattern};
use oxc_ast::ast::{
    ArrowFunctionBody, Expression, ForStatementLeft, FormalParameterKind, FormalParameters,
    Statement, VariableDeclarationKind, VariableDeclarator,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_for_expr(
        &self,
        pattern: &ResolvedPattern,
        iterator: &ResolvedExpression,
        block: &ResolvedBlock,
    ) -> Expression<'a> {
        let loop_variable =
            VariableDeclarator::new(SPAN, self.compile_pattern(pattern), None, None, false, self);
        let loop_statement = Statement::new_for_of_statement(
            SPAN,
            false,
            ForStatementLeft::new_variable_declaration(
                SPAN,
                VariableDeclarationKind::Const,
                [loop_variable],
                false,
                self,
            ),
            self.compile_expr(iterator),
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
