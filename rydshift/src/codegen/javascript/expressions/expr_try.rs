use super::JsCodegen;
use crate::codegen::Codegen;
use crate::registry::ResolvedType;
use crate::semantic::ResolvedExpression;
use oxc_ast::ast::{
    ArrowFunctionBody, BinaryOperator, BindingPattern, Expression, FormalParameterKind,
    FormalParameters, Ident, IdentifierName, Statement, UnaryOperator, VariableDeclarationKind,
    VariableDeclarator,
};
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_try_expr(&self, expr: &ResolvedExpression) -> Expression<'a> {
        let try_name = self.unique_try();
        let temp_name = Ident::from_str_in(&try_name, self);
        let var_decl = Statement::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Const,
            [VariableDeclarator::new(
                SPAN,
                BindingPattern::new_binding_identifier(SPAN, temp_name, self),
                None,
                Some(self.compile_expr(expr)),
                false,
                self,
            )],
            false,
            self,
        );

        let is_result = match &expr.resolved_type {
            ResolvedType::Generic(generic) => generic.base.name == "Result",
            ResolvedType::Named(named) => named.name == "Result",
            ResolvedType::Unknown => true,
            _ => false,
        };

        let (check_statement, return_expression) = if is_result {
            let ok = Expression::new_static_member_expression(
                SPAN,
                Expression::new_identifier(SPAN, temp_name, self),
                IdentifierName::new(SPAN, "ok", self),
                false,
                self,
            );
            (
                Statement::new_if_statement(
                    SPAN,
                    Expression::new_unary_expression(SPAN, UnaryOperator::LogicalNot, ok, self),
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
            ArrowFunctionBody::new_function_body(
                SPAN,
                [],
                [
                    var_decl,
                    check_statement,
                    Statement::new_return_statement(SPAN, Some(return_expression), self),
                ],
                self,
            ),
            self,
        );
        Expression::new_call_expression(SPAN, arrow, None, [], false, self)
    }
}
