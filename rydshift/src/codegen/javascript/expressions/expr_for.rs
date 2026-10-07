use super::JsCodegen;
use crate::codegen::Codegen;
use crate::semantic::ResolvedExpression;
use oxc_ast::ast::{
    ArrowFunctionBody, Expression, ForStatementLeft, FormalParameterKind, FormalParameters,
    Statement, VariableDeclarationKind, VariableDeclarator,
};
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_for_expr(
        &self,
        pattern: &crate::semantic::ResolvedPattern,
        iterator: &ResolvedExpression,
        block: &crate::semantic::ResolvedBlock,
    ) -> Expression<'a> {
        let left = ForStatementLeft::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Const,
            [VariableDeclarator::new(
                SPAN,
                self.compile_pattern(pattern),
                None,
                None,
                false,
                self,
            )],
            false,
            self,
        );
        let for_statement = Statement::new_for_of_statement(
            SPAN,
            false,
            left,
            self.compile_expr(iterator),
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
            ArrowFunctionBody::new_function_body(SPAN, [], [for_statement], self),
            self,
        );
        Expression::new_call_expression(SPAN, arrow, None, [], false, self)
    }
}
