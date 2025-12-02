use super::Codegen;
use crate::semantic::{
    PrimitiveType, ResolvedBinaryOp, ResolvedExpression, ResolvedType, SymbolInfo,
};
use swc_common::DUMMY_SP;
use swc_ecma_ast::{BinExpr, BinaryOp, Expr, ParenExpr};

impl<'a, 'id> Codegen<'a, 'id> {
    pub(crate) fn compile_binary_op(
        &self,
        op: &ResolvedBinaryOp,
        left: &ResolvedExpression<'id>,
        right: &ResolvedExpression<'id>,
    ) -> Expr {
        // use crate::semantic::{PrimitiveType, SymbolInfo}; // These are now imported at the top

        let is_left_bigint = matches!(
            left.resolved_type,
            ResolvedType::Primitive(PrimitiveType::BigInt)
        );
        let is_right_bigint = matches!(
            right.resolved_type,
            ResolvedType::Primitive(PrimitiveType::BigInt)
        );

        // Helper to check if a type is a generic parameter with a relevant trait bound
        let has_trait_bound = |ty: &ResolvedType<'id>| -> bool {
            if let ResolvedType::Named(named) = ty
                && let Some(SymbolInfo::GenericParam { bounds, .. }) =
                    self.module.symbol_table.get(named.id)
            {
                let required_trait = match op {
                    ResolvedBinaryOp::Add => "Add",
                    ResolvedBinaryOp::Sub => "Sub",
                    ResolvedBinaryOp::Mul => "Mul",
                    ResolvedBinaryOp::Div => "Div",
                    ResolvedBinaryOp::Rem => "Rem",
                    ResolvedBinaryOp::Eq | ResolvedBinaryOp::Ne => "PartialEq",
                    ResolvedBinaryOp::Lt
                    | ResolvedBinaryOp::Le
                    | ResolvedBinaryOp::Gt
                    | ResolvedBinaryOp::Ge => "PartialOrd",
                    // Bitwise usually implied by numbers, but could be BitAnd etc.
                    _ => return false,
                };

                for bound in bounds {
                    let bound_name = match bound {
                        ResolvedType::Named(n) => &n.name,
                        ResolvedType::Generic(g) => &g.base.name,
                        _ => continue,
                    };
                    // Match loosely on name (e.g. "Add" vs "std::ops::Add")
                    if bound_name.ends_with(required_trait) {
                        return true;
                    }
                }
            }

            false
        };

        let is_generic_op =
            has_trait_bound(&left.resolved_type) || has_trait_bound(&right.resolved_type);

        // Wrap operands in parentheses to ensure precedence is preserved.
        // The formatter (Biome) will remove unnecessary parentheses.
        let wrap_in_paren = |e: Expr| -> Expr {
            Expr::Paren(ParenExpr {
                span: DUMMY_SP,
                expr: Box::new(e),
            })
        };

        let cast_to_any = |e: Expr| -> Expr {
            Expr::TsAs(swc_ecma_ast::TsAsExpr {
                span: DUMMY_SP,
                expr: Box::new(e),
                type_ann: Box::new(swc_ecma_ast::TsType::TsKeywordType(
                    swc_ecma_ast::TsKeywordType {
                        span: DUMMY_SP,
                        kind: swc_ecma_ast::TsKeywordTypeKind::TsAnyKeyword,
                    },
                )),
            })
        };

        let (left_expr, right_expr) = if is_left_bigint && !is_right_bigint {
            (
                Box::new(wrap_in_paren(self.compile_expr(left))),
                Box::new(wrap_in_paren(
                    self.convert_to_bigint(self.compile_expr(right)),
                )),
            )
        } else if !is_left_bigint && is_right_bigint {
            (
                Box::new(wrap_in_paren(
                    self.convert_to_bigint(self.compile_expr(left)),
                )),
                Box::new(wrap_in_paren(self.compile_expr(right))),
            )
        } else if is_generic_op {
            (
                Box::new(cast_to_any(self.compile_expr(left))),
                Box::new(cast_to_any(self.compile_expr(right))),
            )
        } else {
            (
                Box::new(wrap_in_paren(self.compile_expr(left))),
                Box::new(wrap_in_paren(self.compile_expr(right))),
            )
        };

        let binary_op = match op {
            ResolvedBinaryOp::Add => BinaryOp::Add,
            ResolvedBinaryOp::Sub => BinaryOp::Sub,
            ResolvedBinaryOp::Mul => BinaryOp::Mul,
            ResolvedBinaryOp::Div => BinaryOp::Div,
            ResolvedBinaryOp::Rem => BinaryOp::Mod,
            ResolvedBinaryOp::And => BinaryOp::LogicalAnd,
            ResolvedBinaryOp::Or => BinaryOp::LogicalOr,
            ResolvedBinaryOp::BitAnd => BinaryOp::BitAnd,
            ResolvedBinaryOp::BitOr => BinaryOp::BitOr,
            ResolvedBinaryOp::BitXor => BinaryOp::BitXor,
            ResolvedBinaryOp::Shl => BinaryOp::LShift,
            ResolvedBinaryOp::Shr => BinaryOp::RShift,
            ResolvedBinaryOp::Eq => BinaryOp::EqEqEq,
            ResolvedBinaryOp::Ne => BinaryOp::NotEqEq,
            ResolvedBinaryOp::Lt => BinaryOp::Lt,
            ResolvedBinaryOp::Le => BinaryOp::LtEq,
            ResolvedBinaryOp::Gt => BinaryOp::Gt,
            ResolvedBinaryOp::Ge => BinaryOp::GtEq,
        };

        Expr::Bin(BinExpr {
            span: DUMMY_SP,
            op: binary_op,
            left: left_expr,
            right: right_expr,
        })
    }
}
