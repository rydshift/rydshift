use super::JsCodegen;
use crate::codegen::Codegen;
use crate::codegen::shared::ShimType;
use crate::registry::{PrimitiveType, ResolvedType, SymbolInfo};
use crate::semantic::{ResolvedBinaryOp, ResolvedExpression};
use convert_case::{Case, Casing};
use oxc_allocator::{CloneIn, GetAllocator};
use oxc_ast::ast::{
    Argument, BinaryOperator, Expression, Ident, IdentifierName, LogicalOperator, Str,
    UnaryOperator,
};
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_binary_op(
        &self,
        op: &ResolvedBinaryOp,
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

        let is_concrete_primitive = |resolved_type: &ResolvedType| -> bool {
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
                let has_trait = bounds.iter().any(|bound| match bound {
                    ResolvedType::Named(bound_named) => bound_named.name == trait_name,
                    ResolvedType::Generic(generic) => generic.base.name == trait_name,
                    _ => false,
                });
                has_trait.then(|| name.clone())
            };

        let get_op_trait_info =
            |operator: &ResolvedBinaryOp| -> Option<(&'static str, &'static str, ShimType)> {
                match operator {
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
                }
            };

        let is_generic_param = |resolved_type: &ResolvedType| -> bool {
            if is_concrete_primitive(resolved_type) {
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

        if let Some((trait_name, method_name, shim_type)) = get_op_trait_info(op)
            && let Some(generic_name) =
                get_trait_bounded_generic_name(&left.resolved_type, trait_name)
                    .or_else(|| get_trait_bounded_generic_name(&right.resolved_type, trait_name))
        {
            self.shim_tracker().mark_used(shim_type);
            let impl_name = format!("{}Impl", generic_name.to_case(Case::Camel));
            return Expression::new_call_expression(
                SPAN,
                Expression::new_static_member_expression(
                    SPAN,
                    Expression::new_identifier(SPAN, Ident::from_str_in(&impl_name, self), self),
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
            return self.compile_generic_binary_op(op, left, right);
        }

        let (left_expr, right_expr) = if is_left_bigint && !is_right_bigint {
            (
                self.compile_expr(left),
                self.convert_to_bigint(self.compile_expr(right)),
            )
        } else if !is_left_bigint && is_right_bigint {
            (
                self.convert_to_bigint(self.compile_expr(left)),
                self.compile_expr(right),
            )
        } else {
            (self.compile_expr(left), self.compile_expr(right))
        };

        match op {
            ResolvedBinaryOp::And => Expression::new_logical_expression(
                SPAN,
                left_expr,
                LogicalOperator::And,
                right_expr,
                self,
            ),
            ResolvedBinaryOp::Or => Expression::new_logical_expression(
                SPAN,
                left_expr,
                LogicalOperator::Or,
                right_expr,
                self,
            ),
            _ => Expression::new_binary_expression(
                SPAN,
                left_expr,
                Self::binary_operator(op),
                right_expr,
                self,
            ),
        }
    }

    fn binary_operator(op: &ResolvedBinaryOp) -> BinaryOperator {
        match op {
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
        op: &ResolvedBinaryOp,
        left: &ResolvedExpression,
        right: &ResolvedExpression,
    ) -> Expression<'a> {
        let left_expr = self.compile_expr(left);
        let right_expr = self.compile_expr(right);

        if !matches!(
            op,
            ResolvedBinaryOp::Add
                | ResolvedBinaryOp::Sub
                | ResolvedBinaryOp::Mul
                | ResolvedBinaryOp::Div
                | ResolvedBinaryOp::Rem
        ) {
            return match op {
                ResolvedBinaryOp::And => Expression::new_logical_expression(
                    SPAN,
                    left_expr,
                    LogicalOperator::And,
                    right_expr,
                    self,
                ),
                ResolvedBinaryOp::Or => Expression::new_logical_expression(
                    SPAN,
                    left_expr,
                    LogicalOperator::Or,
                    right_expr,
                    self,
                ),
                _ => Expression::new_binary_expression(
                    SPAN,
                    left_expr,
                    Self::binary_operator(op),
                    right_expr,
                    self,
                ),
            };
        }

        let binary_op = Self::binary_operator(op);
        let typeof_check = |expression: Expression<'a>, type_name: &str| {
            Expression::new_binary_expression(
                SPAN,
                Expression::new_unary_expression(SPAN, UnaryOperator::Typeof, expression, self),
                BinaryOperator::StrictEquality,
                Expression::new_string_literal(SPAN, Str::from_str_in(type_name, self), None, self),
                self,
            )
        };

        let number_op = Expression::new_binary_expression(
            SPAN,
            left_expr.clone_in(self.allocator()),
            binary_op,
            right_expr.clone_in(self.allocator()),
            self,
        );
        let string_or_number = if matches!(op, ResolvedBinaryOp::Add) {
            let string_op = Expression::new_binary_expression(
                SPAN,
                left_expr.clone_in(self.allocator()),
                BinaryOperator::Addition,
                right_expr.clone_in(self.allocator()),
                self,
            );
            Expression::new_conditional_expression(
                SPAN,
                typeof_check(left_expr.clone_in(self.allocator()), "string"),
                string_op,
                number_op,
                self,
            )
        } else {
            number_op
        };
        let bigint_op = Expression::new_binary_expression(
            SPAN,
            left_expr.clone_in(self.allocator()),
            binary_op,
            right_expr,
            self,
        );

        Expression::new_conditional_expression(
            SPAN,
            typeof_check(left_expr, "bigint"),
            bigint_op,
            string_or_number,
            self,
        )
    }
}
