use super::JsCodegen;
use crate::codegen::Codegen;
use crate::semantic::{ResolvedAssignOp, ResolvedExpression, ResolvedExpressionKind};
use oxc_allocator::{CloneIn, GetAllocator};
use oxc_ast::ast::{
    Argument, AssignmentOperator, AssignmentTarget, BinaryOperator, Expression, IdentifierName,
    LogicalOperator, MemberExpression, NumberBase,
};
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_assign(
        &self,
        target: &ResolvedExpression,
        op: &ResolvedAssignOp,
        value: &ResolvedExpression,
    ) -> Expression<'a> {
        if let Some(entry_expr) = self.try_compile_entry_api_assign(target, op, value) {
            return entry_expr;
        }

        let assign_op = match op {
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
        };

        Expression::new_assignment_expression(
            SPAN,
            assign_op,
            self.expr_to_assign_target(self.compile_expr(target)),
            self.compile_expr(value),
            self,
        )
    }

    fn expr_to_assign_target(&self, expr: Expression<'a>) -> AssignmentTarget<'a> {
        match expr {
            Expression::Identifier(ident) => {
                AssignmentTarget::new_assignment_target_identifier(SPAN, ident.name, self)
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
            other => {
                if let Ok(member) = MemberExpression::try_from(other) {
                    AssignmentTarget::from(member)
                } else {
                    eprintln!("Warning: Unsupported assignment target expression type.");
                    AssignmentTarget::new_assignment_target_identifier(
                        SPAN,
                        "__unsupported_assign_target",
                        self,
                    )
                }
            }
        }
    }

    /// Try to compile the entry API pattern: *map.entry(key).or_insert(default) op= value
    /// Transforms to: map.set(key, (map.get(key) ?? default) op value)
    fn try_compile_entry_api_assign(
        &self,
        target: &ResolvedExpression,
        op: &ResolvedAssignOp,
        value: &ResolvedExpression,
    ) -> Option<Expression<'a>> {
        let ResolvedExpressionKind::Dereference {
            inner: deref_inner, ..
        } = &target.kind
        else {
            return None;
        };
        let ResolvedExpressionKind::MethodCall {
            receiver: or_insert_receiver,
            method_name: or_insert_method,
            args: or_insert_args,
            ..
        } = &deref_inner.kind
        else {
            return None;
        };
        if or_insert_method != "or_insert" && or_insert_method != "or_default" {
            return None;
        }
        let ResolvedExpressionKind::MethodCall {
            receiver: map_expr,
            method_name: entry_method,
            args: entry_args,
            ..
        } = &or_insert_receiver.kind
        else {
            return None;
        };
        let [key] = entry_args.as_slice() else {
            return None;
        };

        if entry_method != "entry" {
            return None;
        }

        let map_compiled = self.compile_expr(map_expr);
        let key_compiled = self.compile_expr(key);
        let value_compiled = self.compile_expr(value);
        let default_compiled = if or_insert_method == "or_insert" {
            or_insert_args.first().map_or_else(
                || Expression::new_numeric_literal(SPAN, 0.0, None, NumberBase::Decimal, self),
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

        let binary_op = match op {
            ResolvedAssignOp::Assign => value_compiled.clone_in(self.allocator()),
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
            [Argument::from(key_compiled), Argument::from(binary_op)],
            false,
            self,
        ))
    }
}
