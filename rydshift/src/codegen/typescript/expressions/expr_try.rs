use super::TsCodegen;
use crate::codegen::Codegen;
use crate::registry::ResolvedType;
use crate::semantic::ResolvedExpression;
use oxc_ast::ast::{
    ArrowFunctionBody, BinaryOperator, BindingPattern, Expression, FormalParameterKind,
    FormalParameters, Ident, IdentifierName, Statement, UnaryOperator, VariableDeclarationKind,
    VariableDeclarator,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_try_expr(&self, expression: &ResolvedExpression) -> Expression<'a> {
        let temp_name = Ident::from_str_in(&self.unique_try(), self);
        let variable_declaration = Statement::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Const,
            [VariableDeclarator::new(
                SPAN,
                BindingPattern::new_binding_identifier(SPAN, temp_name, self),
                None,
                Some(self.compile_expr(expression)),
                false,
                self,
            )],
            false,
            self,
        );
        let is_result = match &expression.resolved_type {
            ResolvedType::Generic(generic) => generic.base.name == "Result",
            ResolvedType::Named(named) => named.name == "Result",
            ResolvedType::Unknown => true,
            _ => false,
        };
        let (check_statement, return_expression) = if is_result {
            let ok_member = Expression::new_static_member_expression(
                SPAN,
                Expression::new_identifier(SPAN, temp_name, self),
                IdentifierName::new(SPAN, "ok", self),
                false,
                self,
            );
            (
                Statement::new_if_statement(
                    SPAN,
                    Expression::new_unary_expression(
                        SPAN,
                        UnaryOperator::LogicalNot,
                        ok_member,
                        self,
                    ),
                    Statement::new_throw_statement(
                        SPAN,
                        Expression::new_identifier(SPAN, temp_name, self),
                        self,
                    ),
                    None,
                    self,
                ),
                Expression::new_static_member_expression(
                    SPAN,
                    Expression::new_identifier(SPAN, temp_name, self),
                    IdentifierName::new(SPAN, "value", self),
                    false,
                    self,
                ),
            )
        } else {
            (
                Statement::new_if_statement(
                    SPAN,
                    Expression::new_binary_expression(
                        SPAN,
                        Expression::new_identifier(SPAN, temp_name, self),
                        BinaryOperator::StrictEquality,
                        Expression::new_null_literal(SPAN, self),
                        self,
                    ),
                    Statement::new_return_statement(SPAN, Some(self.undefined_expr()), self),
                    None,
                    self,
                ),
                Expression::new_identifier(SPAN, temp_name, self),
            )
        };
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
                ArrowFunctionBody::new_function_body(
                    SPAN,
                    [],
                    [
                        variable_declaration,
                        check_statement,
                        Statement::new_return_statement(SPAN, Some(return_expression), self),
                    ],
                    self,
                ),
                self,
            ),
            None,
            [],
            false,
            self,
        )
    }
}
