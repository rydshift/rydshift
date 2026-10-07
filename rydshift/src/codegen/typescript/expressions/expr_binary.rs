use super::TsCodegen;
use crate::codegen::Codegen;
use crate::codegen::shared::ShimType;
use crate::registry::{PrimitiveType, ResolvedType, SymbolInfo};
use crate::semantic::{ResolvedBinaryOp, ResolvedExpression};
use convert_case::{Case, Casing};
use oxc_allocator::{CloneIn, GetAllocator};
use oxc_ast::ast::{
    Argument, BinaryOperator, Expression, Ident, IdentifierName, LogicalOperator, Str, TSType,
    UnaryOperator,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_binary_op(
        &self,
        operator: &ResolvedBinaryOp,
        left: &ResolvedExpression,
        right: &ResolvedExpression,
    ) -> Expression<'a> {
        let is_left_bigint = matches!(
            left.resolved_type,
            ResolvedType::Primitive(PrimitiveType::BigInt)
        );
        let is_right_bigint = matches!(
            right.resolved_type,
            ResolvedType::Primitive(PrimitiveType::BigInt)
        );
        let is_concrete_primitive = |resolved_type: &ResolvedType| {
            matches!(
                resolved_type,
                ResolvedType::Primitive(PrimitiveType::Number)
                    | ResolvedType::Primitive(PrimitiveType::BigInt)
                    | ResolvedType::Primitive(PrimitiveType::String)
                    | ResolvedType::Primitive(PrimitiveType::Bool)
            )
        };
        let get_trait_bounded_generic_name =
            |resolved_type: &ResolvedType, trait_name: &str| -> Option<String> {
                if is_concrete_primitive(resolved_type) {
                    return None;
                }
                let ResolvedType::Named(named) = resolved_type else {
                    return None;
                };
                let Some(SymbolInfo::GenericParam { name, bounds, .. }) =
                    self.module.symbol_table.get(named.id)
                else {
                    return None;
                };
                bounds
                    .iter()
                    .any(|bound| match bound {
                        ResolvedType::Named(bound_named) => bound_named.name == trait_name,
                        ResolvedType::Generic(generic) => generic.base.name == trait_name,
                        _ => false,
                    })
                    .then(|| name.clone())
            };
        let operation_trait_info = match operator {
            ResolvedBinaryOp::Add => Some(("Add", "add", ShimType::Add)),
            ResolvedBinaryOp::Sub => Some(("Sub", "sub", ShimType::Sub)),
            ResolvedBinaryOp::Mul => Some(("Mul", "mul", ShimType::Mul)),
            ResolvedBinaryOp::Div => Some(("Div", "div", ShimType::Div)),
            ResolvedBinaryOp::Rem => Some(("Rem", "rem", ShimType::Rem)),
            ResolvedBinaryOp::BitAnd => Some(("BitAnd", "bitAnd", ShimType::BitAnd)),
            ResolvedBinaryOp::BitOr => Some(("BitOr", "bitOr", ShimType::BitOr)),
            ResolvedBinaryOp::BitXor => Some(("BitXor", "bitXor", ShimType::BitXor)),
            ResolvedBinaryOp::Shl => Some(("Shl", "shl", ShimType::Shl)),
            ResolvedBinaryOp::Shr => Some(("Shr", "shr", ShimType::Shr)),
            _ => None,
        };
        let is_generic_param = |resolved_type: &ResolvedType| {
            if is_concrete_primitive(resolved_type)
                || matches!(resolved_type, ResolvedType::Unknown)
            {
                return false;
            }
            let ResolvedType::Named(named) = resolved_type else {
                return false;
            };
            let Some(SymbolInfo::GenericParam { bounds, .. }) =
                self.module.symbol_table.get(named.id)
            else {
                return false;
            };
            bounds.iter().any(|bound| {
                matches!(
                    bound,
                    ResolvedType::Named(bound_named)
                        if matches!(bound_named.name.as_str(), "Sub" | "Mul" | "Div" | "Rem")
                )
            })
        };

        if let Some((trait_name, method_name, shim_type)) = operation_trait_info
            && let Some(generic_name) =
                get_trait_bounded_generic_name(&left.resolved_type, trait_name)
                    .or_else(|| get_trait_bounded_generic_name(&right.resolved_type, trait_name))
        {
            self.shim_tracker().mark_used(shim_type);
            let implementation_name = format!("{}Impl", generic_name.to_case(Case::Camel));
            return Expression::new_call_expression(
                SPAN,
                Expression::new_static_member_expression(
                    SPAN,
                    Expression::new_identifier(
                        SPAN,
                        Ident::from_str_in(&implementation_name, self),
                        self,
                    ),
                    IdentifierName::new(SPAN, method_name, self),
                    false,
                    self,
                ),
                None,
                [
                    Argument::from(self.compile_expr(left)),
                    Argument::from(self.compile_expr(right)),
                ],
                false,
                self,
            );
        }

        if is_generic_param(&left.resolved_type) || is_generic_param(&right.resolved_type) {
            return self.compile_generic_binary_op(operator, left, right);
        }
        let left_expression = if !is_left_bigint && is_right_bigint {
            self.convert_to_bigint(self.compile_expr(left))
        } else {
            self.compile_expr(left)
        };
        let right_expression = if is_left_bigint && !is_right_bigint {
            self.convert_to_bigint(self.compile_expr(right))
        } else {
            self.compile_expr(right)
        };
        match operator {
            ResolvedBinaryOp::And => Expression::new_logical_expression(
                SPAN,
                left_expression,
                LogicalOperator::And,
                right_expression,
                self,
            ),
            ResolvedBinaryOp::Or => Expression::new_logical_expression(
                SPAN,
                left_expression,
                LogicalOperator::Or,
                right_expression,
                self,
            ),
            _ => Expression::new_binary_expression(
                SPAN,
                left_expression,
                Self::binary_operator(operator),
                right_expression,
                self,
            ),
        }
    }

    fn binary_operator(operator: &ResolvedBinaryOp) -> BinaryOperator {
        match operator {
            ResolvedBinaryOp::Add => BinaryOperator::Addition,
            ResolvedBinaryOp::Sub => BinaryOperator::Subtraction,
            ResolvedBinaryOp::Mul => BinaryOperator::Multiplication,
            ResolvedBinaryOp::Div => BinaryOperator::Division,
            ResolvedBinaryOp::Rem => BinaryOperator::Remainder,
            ResolvedBinaryOp::BitAnd => BinaryOperator::BitwiseAnd,
            ResolvedBinaryOp::BitOr => BinaryOperator::BitwiseOR,
            ResolvedBinaryOp::BitXor => BinaryOperator::BitwiseXOR,
            ResolvedBinaryOp::Shl => BinaryOperator::ShiftLeft,
            ResolvedBinaryOp::Shr => BinaryOperator::ShiftRight,
            ResolvedBinaryOp::Eq => BinaryOperator::StrictEquality,
            ResolvedBinaryOp::Ne => BinaryOperator::StrictInequality,
            ResolvedBinaryOp::Lt => BinaryOperator::LessThan,
            ResolvedBinaryOp::Le => BinaryOperator::LessEqualThan,
            ResolvedBinaryOp::Gt => BinaryOperator::GreaterThan,
            ResolvedBinaryOp::Ge => BinaryOperator::GreaterEqualThan,
            ResolvedBinaryOp::And | ResolvedBinaryOp::Or => BinaryOperator::Addition,
        }
    }

    fn compile_generic_binary_op(
        &self,
        operator: &ResolvedBinaryOp,
        left: &ResolvedExpression,
        right: &ResolvedExpression,
    ) -> Expression<'a> {
        let left_expression = self.compile_expr(left);
        let right_expression = self.compile_expr(right);
        let arithmetic_operator = match operator {
            ResolvedBinaryOp::Add => Some(BinaryOperator::Addition),
            ResolvedBinaryOp::Sub => Some(BinaryOperator::Subtraction),
            ResolvedBinaryOp::Mul => Some(BinaryOperator::Multiplication),
            ResolvedBinaryOp::Div => Some(BinaryOperator::Division),
            ResolvedBinaryOp::Rem => Some(BinaryOperator::Remainder),
            _ => None,
        };
        let Some(arithmetic_operator) = arithmetic_operator else {
            return match operator {
                ResolvedBinaryOp::And => Expression::new_logical_expression(
                    SPAN,
                    left_expression,
                    LogicalOperator::And,
                    right_expression,
                    self,
                ),
                ResolvedBinaryOp::Or => Expression::new_logical_expression(
                    SPAN,
                    left_expression,
                    LogicalOperator::Or,
                    right_expression,
                    self,
                ),
                _ => Expression::new_binary_expression(
                    SPAN,
                    left_expression,
                    Self::binary_operator(operator),
                    right_expression,
                    self,
                ),
            };
        };
        let typeof_check = |expression: Expression<'a>, type_name: &str| {
            Expression::new_binary_expression(
                SPAN,
                Expression::new_unary_expression(SPAN, UnaryOperator::Typeof, expression, self),
                BinaryOperator::StrictEquality,
                Expression::new_string_literal(SPAN, Str::from_str_in(type_name, self), None, self),
                self,
            )
        };
        let cast_to = |expression: Expression<'a>, type_name: &str| {
            let type_annotation = match type_name {
                "string" => TSType::new_ts_string_keyword(SPAN, self),
                "bigint" => TSType::new_ts_big_int_keyword(SPAN, self),
                _ => TSType::new_ts_number_keyword(SPAN, self),
            };
            Expression::new_ts_as_expression(SPAN, expression, type_annotation, self)
        };
        let number_operation = Expression::new_binary_expression(
            SPAN,
            cast_to(left_expression.clone_in(self.allocator()), "number"),
            arithmetic_operator,
            cast_to(right_expression.clone_in(self.allocator()), "number"),
            self,
        );
        let string_or_number = if matches!(operator, ResolvedBinaryOp::Add) {
            let string_operation = Expression::new_binary_expression(
                SPAN,
                left_expression.clone_in(self.allocator()),
                BinaryOperator::Addition,
                cast_to(right_expression.clone_in(self.allocator()), "string"),
                self,
            );
            Expression::new_conditional_expression(
                SPAN,
                typeof_check(left_expression.clone_in(self.allocator()), "string"),
                string_operation,
                number_operation,
                self,
            )
        } else {
            number_operation
        };
        let bigint_operation = Expression::new_binary_expression(
            SPAN,
            left_expression.clone_in(self.allocator()),
            arithmetic_operator,
            cast_to(right_expression.clone_in(self.allocator()), "bigint"),
            self,
        );
        Expression::new_conditional_expression(
            SPAN,
            typeof_check(left_expression, "bigint"),
            bigint_operation,
            string_or_number,
            self,
        )
    }
}
