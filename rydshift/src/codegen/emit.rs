//! Printing a generated oxc program to source text.

use oxc_ast::ast::Program;

/// Print a generated program. oxc's printer inserts the parentheses precedence requires,
/// so the AST never carries parenthesized expressions.
pub fn emit_program(program: &Program<'_>) -> String {
    oxc_codegen::Codegen::new().build(program).code
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxc_allocator::Allocator;
    use oxc_ast::ast::{
        ArrowFunctionBody, BinaryOperator, Expression, FormalParameterKind, FormalParameters,
        SourceType, Statement, TSType, TSTypeName,
    };
    use oxc_ast::builder::AstBuilder;
    use oxc_span::SPAN;

    fn print<'a>(builder: &AstBuilder<'a>, expression: Expression<'a>) -> String {
        let program = Program::new(
            SPAN,
            SourceType::ts(),
            "",
            [],
            None,
            [],
            [Statement::new_expression_statement(
                SPAN, expression, builder,
            )],
            builder,
        );
        emit_program(&program)
    }

    #[test]
    fn test_object_under_const_assertion_is_parenthesized() {
        let allocator = Allocator::default();
        let builder = AstBuilder::new(&allocator);
        let body = ArrowFunctionBody::new_ts_as_expression(
            SPAN,
            Expression::new_object_expression(SPAN, [], &builder),
            TSType::new_ts_type_reference(
                SPAN,
                TSTypeName::new_identifier_reference(SPAN, "const", &builder),
                None,
                &builder,
            ),
            &builder,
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
                &builder,
            ),
            None,
            body,
            &builder,
        );
        let code = print(&builder, arrow);
        assert!(code.contains("() => ({}) as const"), "{code}");
    }

    #[test]
    fn test_right_operand_of_equal_precedence_keeps_parentheses() {
        let allocator = Allocator::default();
        let builder = AstBuilder::new(&allocator);
        let inner = Expression::new_binary_expression(
            SPAN,
            Expression::new_identifier(SPAN, "b", &builder),
            BinaryOperator::Subtraction,
            Expression::new_identifier(SPAN, "c", &builder),
            &builder,
        );
        let outer = Expression::new_binary_expression(
            SPAN,
            Expression::new_identifier(SPAN, "a", &builder),
            BinaryOperator::Subtraction,
            inner,
            &builder,
        );
        let code = print(&builder, outer);
        assert!(code.contains("a - (b - c)"), "{code}");
    }
}
