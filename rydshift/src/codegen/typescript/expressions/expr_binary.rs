use super::TsCodegen;
use crate::codegen::Codegen;
use crate::codegen::shared::ShimType;
use crate::registry::{PrimitiveType, ResolvedType, SymbolInfo};
use crate::semantic::{ResolvedBinaryOp, ResolvedExpression, ResolvedExpressionKind};
use convert_case::{Case, Casing};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    BinExpr, BinaryOp, CallExpr, Callee, CondExpr, Expr, ExprOrSpread, Ident, IdentName, Lit,
    MemberExpr, MemberProp, ParenExpr, Str,
};

impl<'a> TsCodegen<'a> {
    /// Get the precedence of a binary operator (higher = binds tighter)
    fn op_precedence(op: &ResolvedBinaryOp) -> u8 {
        match op {
            ResolvedBinaryOp::Or => 1,
            ResolvedBinaryOp::And => 2,
            ResolvedBinaryOp::BitOr => 3,
            ResolvedBinaryOp::BitXor => 4,
            ResolvedBinaryOp::BitAnd => 5,
            ResolvedBinaryOp::Eq | ResolvedBinaryOp::Ne => 6,
            ResolvedBinaryOp::Lt
            | ResolvedBinaryOp::Le
            | ResolvedBinaryOp::Gt
            | ResolvedBinaryOp::Ge => 7,
            ResolvedBinaryOp::Shl | ResolvedBinaryOp::Shr => 8,
            ResolvedBinaryOp::Add | ResolvedBinaryOp::Sub => 9,
            ResolvedBinaryOp::Mul | ResolvedBinaryOp::Div | ResolvedBinaryOp::Rem => 10,
        }
    }

    /// Wrap an expression in parentheses if it's a binary operation with lower precedence
    fn maybe_paren(
        &self,
        expr: Expr,
        child_op: Option<&ResolvedBinaryOp>,
        parent_op: &ResolvedBinaryOp,
    ) -> Expr {
        if let Some(child) = child_op {
            // If child has lower precedence than parent, wrap in parens
            if Self::op_precedence(child) < Self::op_precedence(parent_op) {
                return Expr::Paren(ParenExpr {
                    span: DUMMY_SP,
                    expr: Box::new(expr),
                });
            }
        }
        expr
    }

    /// Extract the operator from a resolved expression if it's a binary op
    fn get_binary_op(expr: &ResolvedExpression) -> Option<&ResolvedBinaryOp> {
        match &expr.kind {
            ResolvedExpressionKind::BinaryOp { op, .. } => Some(op),
            _ => None,
        }
    }

    pub(crate) fn compile_binary_op(
        &self,
        op: &ResolvedBinaryOp,
        left: &ResolvedExpression,
        right: &ResolvedExpression,
    ) -> Expr {
        let is_left_bigint = matches!(
            left.resolved_type,
            ResolvedType::Primitive(PrimitiveType::BigInt)
        );
        let is_right_bigint = matches!(
            right.resolved_type,
            ResolvedType::Primitive(PrimitiveType::BigInt)
        );

        // Helper to check if a type is a known concrete primitive (number, bigint, string, bool)
        let is_concrete_primitive = |ty: &ResolvedType| -> bool {
            matches!(
                ty,
                ResolvedType::Primitive(PrimitiveType::Number)
                    | ResolvedType::Primitive(PrimitiveType::BigInt)
                    | ResolvedType::Primitive(PrimitiveType::String)
                    | ResolvedType::Primitive(PrimitiveType::Bool)
            )
        };

        // Helper to get generic parameter name if it has a specific trait bound
        // Returns Some(name) if the type is a generic param with the specified bound
        let get_trait_bounded_generic_name =
            |ty: &ResolvedType, trait_name: &str| -> Option<String> {
                if is_concrete_primitive(ty) {
                    return None;
                }
                match ty {
                    ResolvedType::Named(named) => {
                        if let Some(info) = self.module.symbol_table.get(named.id)
                            && let SymbolInfo::GenericParam { name, bounds, .. } = info
                        {
                            let has_trait = bounds.iter().any(|bound| {
                                if let ResolvedType::Named(bound_named) = bound {
                                    bound_named.name == trait_name
                                } else if let ResolvedType::Generic(g) = bound {
                                    g.base.name == trait_name
                                } else {
                                    false
                                }
                            });
                            if has_trait {
                                return Some(name.clone());
                            }
                        }
                        None
                    }
                    _ => None,
                }
            };

        // Helper to get the trait name and method name for a binary operator
        let get_op_trait_info =
            |op: &ResolvedBinaryOp| -> Option<(&'static str, &'static str, ShimType)> {
                match op {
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
                    _ => None, // Comparison and logical ops don't have trait shims
                }
            };

        // Helper to check if a type is a generic parameter that needs runtime type checking
        // We only want runtime checks for actual generic parameters like T in `fn add<T: Add>(a: T, b: T)`
        // NOT for Unknown types (which just mean the semantic analyzer couldn't resolve the type)
        let is_generic_param = |ty: &ResolvedType| -> bool {
            // If it's a concrete primitive, definitely not generic
            if is_concrete_primitive(ty) {
                return false;
            }
            match ty {
                // Unknown types should NOT trigger runtime checks - they're just unresolved types
                ResolvedType::Unknown => false,
                // Check if this is a generic parameter
                ResolvedType::Named(named) => {
                    // Check if this is a GenericParam symbol with arithmetic bounds
                    if let Some(info) = self.module.symbol_table.get(named.id)
                        && let SymbolInfo::GenericParam { bounds, .. } = info
                    {
                        // Only trigger runtime checks if the generic has NON-Add arithmetic bounds
                        // Add-bounded generics use delegates
                        return bounds.iter().any(|bound| {
                            if let ResolvedType::Named(bound_named) = bound {
                                // Exclude Add since we use delegates for it
                                matches!(bound_named.name.as_str(), "Sub" | "Mul" | "Div" | "Rem")
                            } else {
                                false
                            }
                        });
                    }
                    false
                }
                _ => false,
            }
        };

        // Check if this operation uses a trait-bounded generic
        // Rust's `a + b` is syntactic sugar for `Add::add(a, b)`, etc.
        if let Some((trait_name, method_name, shim_type)) = get_op_trait_info(op) {
            // Check either operand for the trait-bounded generic
            if let Some(generic_name) =
                get_trait_bounded_generic_name(&left.resolved_type, trait_name)
                    .or_else(|| get_trait_bounded_generic_name(&right.resolved_type, trait_name))
            {
                // Mark the shim type as used
                self.shim_tracker().mark_used(shim_type);

                // Generate: {generic}Impl.{method}(left, right)
                let impl_name = format!("{}Impl", generic_name.to_case(Case::Camel));
                let left_expr = self.compile_expr(left);
                let right_expr = self.compile_expr(right);

                return Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(Ident::new(
                            impl_name.into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        prop: MemberProp::Ident(IdentName::new(method_name.into(), DUMMY_SP)),
                    }))),
                    args: vec![
                        ExprOrSpread {
                            spread: None,
                            expr: Box::new(left_expr),
                        },
                        ExprOrSpread {
                            spread: None,
                            expr: Box::new(right_expr),
                        },
                    ],
                    type_args: None,
                    ctxt: SyntaxContext::empty(),
                });
            }
        }

        // Only use generic handling if at least one operand is a generic parameter with non-Add arithmetic bounds
        let is_generic_op =
            is_generic_param(&left.resolved_type) || is_generic_param(&right.resolved_type);

        // For generic arithmetic ops (non-Add), generate runtime type checks
        if is_generic_op {
            return self.compile_generic_binary_op(op, left, right);
        }

        // Get the child operators for precedence checking
        let left_child_op = Self::get_binary_op(left);
        let right_child_op = Self::get_binary_op(right);

        let (left_expr, right_expr) = if is_left_bigint && !is_right_bigint {
            (
                Box::new(self.maybe_paren(self.compile_expr(left), left_child_op, op)),
                Box::new(self.convert_to_bigint(self.maybe_paren(
                    self.compile_expr(right),
                    right_child_op,
                    op,
                ))),
            )
        } else if !is_left_bigint && is_right_bigint {
            (
                Box::new(self.convert_to_bigint(self.maybe_paren(
                    self.compile_expr(left),
                    left_child_op,
                    op,
                ))),
                Box::new(self.maybe_paren(self.compile_expr(right), right_child_op, op)),
            )
        } else {
            (
                Box::new(self.maybe_paren(self.compile_expr(left), left_child_op, op)),
                Box::new(self.maybe_paren(self.compile_expr(right), right_child_op, op)),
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

    /// Compile a generic binary operation with runtime type checks:
    /// typeof a === 'bigint' ? a + (b as bigint)
    ///     : typeof a === 'string' ? a + (b as string)
    ///         : typeof a === 'object' && a !== null && 'add' in a ? a.add(a, b)
    ///             : (a as number) + (b as number)
    fn compile_generic_binary_op(
        &self,
        op: &ResolvedBinaryOp,
        left: &ResolvedExpression,
        right: &ResolvedExpression,
    ) -> Expr {
        let left_expr = self.compile_expr(left);
        let right_expr = self.compile_expr(right);

        let binary_op = match op {
            ResolvedBinaryOp::Add => BinaryOp::Add,
            ResolvedBinaryOp::Sub => BinaryOp::Sub,
            ResolvedBinaryOp::Mul => BinaryOp::Mul,
            ResolvedBinaryOp::Div => BinaryOp::Div,
            ResolvedBinaryOp::Rem => BinaryOp::Mod,
            _ => {
                // For non-arithmetic ops, just do the operation directly
                return Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: match op {
                        ResolvedBinaryOp::And => BinaryOp::LogicalAnd,
                        ResolvedBinaryOp::Or => BinaryOp::LogicalOr,
                        ResolvedBinaryOp::Eq => BinaryOp::EqEqEq,
                        ResolvedBinaryOp::Ne => BinaryOp::NotEqEq,
                        ResolvedBinaryOp::Lt => BinaryOp::Lt,
                        ResolvedBinaryOp::Le => BinaryOp::LtEq,
                        ResolvedBinaryOp::Gt => BinaryOp::Gt,
                        ResolvedBinaryOp::Ge => BinaryOp::GtEq,
                        _ => BinaryOp::Add, // fallback
                    },
                    left: Box::new(left_expr),
                    right: Box::new(right_expr),
                });
            }
        };

        // Helper to create: typeof x === 'type'
        let typeof_check = |expr: Expr, type_str: &str| -> Expr {
            Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::EqEqEq,
                left: Box::new(Expr::Unary(swc_core::ecma::ast::UnaryExpr {
                    span: DUMMY_SP,
                    op: swc_core::ecma::ast::UnaryOp::TypeOf,
                    arg: Box::new(expr),
                })),
                right: Box::new(Expr::Lit(Lit::Str(Str {
                    span: DUMMY_SP,
                    value: type_str.into(),
                    raw: None,
                }))),
            })
        };

        // Helper to cast: (x as Type)
        let cast_to = |expr: Expr, kind: swc_core::ecma::ast::TsKeywordTypeKind| -> Expr {
            Expr::Paren(swc_core::ecma::ast::ParenExpr {
                span: DUMMY_SP,
                expr: Box::new(Expr::TsAs(swc_core::ecma::ast::TsAsExpr {
                    span: DUMMY_SP,
                    expr: Box::new(expr),
                    type_ann: Box::new(swc_core::ecma::ast::TsType::TsKeywordType(
                        swc_core::ecma::ast::TsKeywordType {
                            span: DUMMY_SP,
                            kind,
                        },
                    )),
                })),
            })
        };

        // Build: (a as number) + (b as number) - the default/number case
        let number_op = Expr::Bin(BinExpr {
            span: DUMMY_SP,
            op: binary_op,
            left: Box::new(cast_to(
                left_expr.clone(),
                swc_core::ecma::ast::TsKeywordTypeKind::TsNumberKeyword,
            )),
            right: Box::new(cast_to(
                right_expr.clone(),
                swc_core::ecma::ast::TsKeywordTypeKind::TsNumberKeyword,
            )),
        });

        // Build: a + (b as string) - for strings (only for Add)
        // For non-Add ops, strings don't apply so we fall through to number
        let string_or_number = if matches!(op, ResolvedBinaryOp::Add) {
            let string_op = Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::Add,
                left: Box::new(left_expr.clone()),
                right: Box::new(cast_to(
                    right_expr.clone(),
                    swc_core::ecma::ast::TsKeywordTypeKind::TsStringKeyword,
                )),
            });
            Expr::Cond(CondExpr {
                span: DUMMY_SP,
                test: Box::new(typeof_check(left_expr.clone(), "string")),
                cons: Box::new(string_op),
                alt: Box::new(number_op),
            })
        } else {
            number_op
        };

        // Build: a + (b as bigint) - for bigints
        let bigint_op = Expr::Bin(BinExpr {
            span: DUMMY_SP,
            op: binary_op,
            left: Box::new(left_expr.clone()),
            right: Box::new(cast_to(
                right_expr.clone(),
                swc_core::ecma::ast::TsKeywordTypeKind::TsBigIntKeyword,
            )),
        });

        // Build: typeof a === 'bigint' ? bigint_op : string_or_number
        Expr::Cond(CondExpr {
            span: DUMMY_SP,
            test: Box::new(typeof_check(left_expr, "bigint")),
            cons: Box::new(bigint_op),
            alt: Box::new(string_or_number),
        })
    }
}
