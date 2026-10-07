use super::TsCodegen;
use crate::codegen::Codegen;
use crate::semantic::{ResolvedAssignOp, ResolvedExpression, ResolvedExpressionKind};
use oxc_allocator::{ArenaVec, CloneIn, GetAllocator};
use oxc_ast::ast::{
    Argument, AssignmentOperator, AssignmentTarget, BinaryOperator, Expression, IdentifierName,
    LogicalOperator, MemberExpression, NumberBase,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_assign(
        &self,
        target: &ResolvedExpression,
        operator: &ResolvedAssignOp,
        value: &ResolvedExpression,
    ) -> Expression<'a> {
        if let Some(entry_expression) = self.try_compile_entry_api_assign(target, operator, value) {
            return entry_expression;
        }
        Expression::new_assignment_expression(
            SPAN,
            Self::assignment_operator(operator),
            self.expr_to_assign_target(self.compile_expr(target)),
            self.compile_expr(value),
            self,
        )
    }

    fn assignment_operator(operator: &ResolvedAssignOp) -> AssignmentOperator {
        match operator {
            ResolvedAssignOp::Assign => AssignmentOperator::Assign,
            ResolvedAssignOp::AddAssign => AssignmentOperator::Addition,
            ResolvedAssignOp::SubAssign => AssignmentOperator::Subtraction,
            ResolvedAssignOp::MulAssign => AssignmentOperator::Multiplication,
            ResolvedAssignOp::DivAssign => AssignmentOperator::Division,
            ResolvedAssignOp::RemAssign => AssignmentOperator::Remainder,
            ResolvedAssignOp::BitAndAssign => AssignmentOperator::BitwiseAnd,
            ResolvedAssignOp::BitOrAssign => AssignmentOperator::BitwiseOR,
            ResolvedAssignOp::BitXorAssign => AssignmentOperator::BitwiseXOR,
            ResolvedAssignOp::ShlAssign => AssignmentOperator::ShiftLeft,
            ResolvedAssignOp::ShrAssign => AssignmentOperator::ShiftRight,
        }
    }

    fn expr_to_assign_target(&self, expression: Expression<'a>) -> AssignmentTarget<'a> {
        match expression {
            Expression::Identifier(identifier) => {
                AssignmentTarget::new_assignment_target_identifier(SPAN, identifier.name, self)
            }
            Expression::CallExpression(_) => {
                eprintln!(
                    "Warning: Cannot assign to call expression result. This pattern (e.g., *map.entry(k).or_insert(v) += n) is not yet supported."
                );
                AssignmentTarget::new_assignment_target_identifier(
                    SPAN,
                    "__unsupported_assign_target",
                    self,
                )
            }
            other => match MemberExpression::try_from(other) {
                Ok(member) => AssignmentTarget::from(member),
                Err(_) => {
                    eprintln!("Warning: Unsupported assignment target expression type.");
                    AssignmentTarget::new_assignment_target_identifier(
                        SPAN,
                        "__unsupported_assign_target",
                        self,
                    )
                }
            },
        }
    }

    /// Compile `*map.entry(key).or_insert(default) op= value` as one insertion.
    fn try_compile_entry_api_assign(
        &self,
        target: &ResolvedExpression,
        operator: &ResolvedAssignOp,
        value: &ResolvedExpression,
    ) -> Option<Expression<'a>> {
        let ResolvedExpressionKind::Dereference {
            inner: dereference_inner,
            ..
        } = &target.kind
        else {
            return None;
        };
        let ResolvedExpressionKind::MethodCall {
            receiver: or_insert_receiver,
            method_name: or_insert_method,
            args: or_insert_args,
            ..
        } = &dereference_inner.kind
        else {
            return None;
        };
        if or_insert_method != "or_insert" && or_insert_method != "or_default" {
            return None;
        }
        let ResolvedExpressionKind::MethodCall {
            receiver: map_expression,
            method_name: entry_method,
            args: entry_args,
            ..
        } = &or_insert_receiver.kind
        else {
            return None;
        };
        let [key_expression] = entry_args.as_slice() else {
            return None;
        };
        if entry_method != "entry" {
            return None;
        }

        let map_compiled = self.compile_expr(map_expression);
        let key_compiled = self.compile_expr(key_expression);
        let value_compiled = self.compile_expr(value);
        let default_compiled = if or_insert_method == "or_insert" {
            or_insert_args.first().map_or_else(
                || self.number_literal(0.0),
                |argument| self.compile_expr(argument),
            )
        } else {
            Expression::new_numeric_literal(SPAN, 0.0, None, NumberBase::Decimal, self)
        };
        let get_call = Expression::new_call_expression(
            SPAN,
            Expression::new_static_member_expression(
                SPAN,
                map_compiled.clone_in(self.allocator()),
                IdentifierName::new(SPAN, "get", self),
                false,
                self,
            ),
            None,
            [Argument::from(key_compiled.clone_in(self.allocator()))],
            false,
            self,
        );
        let get_or_default = Expression::new_logical_expression(
            SPAN,
            get_call,
            LogicalOperator::Coalesce,
            default_compiled,
            self,
        );
        let computed_value = match operator {
            ResolvedAssignOp::Assign => value_compiled,
            ResolvedAssignOp::AddAssign => Expression::new_binary_expression(
                SPAN,
                get_or_default,
                BinaryOperator::Addition,
                value_compiled,
                self,
            ),
            ResolvedAssignOp::SubAssign => Expression::new_binary_expression(
                SPAN,
                get_or_default,
                BinaryOperator::Subtraction,
                value_compiled,
                self,
            ),
            ResolvedAssignOp::MulAssign => Expression::new_binary_expression(
                SPAN,
                get_or_default,
                BinaryOperator::Multiplication,
                value_compiled,
                self,
            ),
            ResolvedAssignOp::DivAssign => Expression::new_binary_expression(
                SPAN,
                get_or_default,
                BinaryOperator::Division,
                value_compiled,
                self,
            ),
            _ => Expression::new_binary_expression(
                SPAN,
                get_or_default,
                BinaryOperator::Addition,
                value_compiled,
                self,
            ),
        };
        let arguments = ArenaVec::from_iter_in(
            [Argument::from(key_compiled), Argument::from(computed_value)],
            self,
        );
        Some(Expression::new_call_expression(
            SPAN,
            Expression::new_static_member_expression(
                SPAN,
                map_compiled,
                IdentifierName::new(SPAN, "insert", self),
                false,
                self,
            ),
            None,
            arguments,
            false,
            self,
        ))
    }
}
