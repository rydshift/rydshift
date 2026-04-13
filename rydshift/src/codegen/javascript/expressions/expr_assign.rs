use super::JsCodegen;
use crate::codegen::Codegen;
use crate::semantic::{ResolvedAssignOp, ResolvedExpression, ResolvedExpressionKind};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    AssignExpr, AssignOp, BinExpr, BinaryOp, CallExpr, Callee, Expr, ExprOrSpread, Ident,
    IdentName, MemberExpr, MemberProp, ParenExpr,
};

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_assign(
        &self,
        target: &ResolvedExpression,
        op: &ResolvedAssignOp,
        value: &ResolvedExpression,
    ) -> Expr {
        // Check for entry API pattern: *map.entry(key).or_insert(default) op= value
        if let Some(entry_expr) = self.try_compile_entry_api_assign(target, op, value) {
            return entry_expr;
        }

        let target_expr = self.compile_expr(target);
        let value_expr = self.compile_expr(value);

        // Map ResolvedAssignOp to SWC AssignOp
        let assign_op = match op {
            ResolvedAssignOp::Assign => AssignOp::Assign,
            ResolvedAssignOp::AddAssign => AssignOp::AddAssign,
            ResolvedAssignOp::SubAssign => AssignOp::SubAssign,
            ResolvedAssignOp::MulAssign => AssignOp::MulAssign,
            ResolvedAssignOp::DivAssign => AssignOp::DivAssign,
            ResolvedAssignOp::RemAssign => AssignOp::ModAssign,
            ResolvedAssignOp::BitAndAssign => AssignOp::BitAndAssign,
            ResolvedAssignOp::BitOrAssign => AssignOp::BitOrAssign,
            ResolvedAssignOp::BitXorAssign => AssignOp::BitXorAssign,
            ResolvedAssignOp::ShlAssign => AssignOp::LShiftAssign,
            ResolvedAssignOp::ShrAssign => AssignOp::RShiftAssign,
        };

        // Convert target to AssignTarget
        let left = self.expr_to_assign_target(target_expr);

        Expr::Assign(AssignExpr {
            span: DUMMY_SP,
            op: assign_op,
            left,
            right: Box::new(value_expr),
        })
    }
    /// Convert an Expr to an AssignTarget for use in assignment expressions
    fn expr_to_assign_target(&self, expr: Expr) -> swc_core::ecma::ast::AssignTarget {
        match expr {
            Expr::Ident(ident) => swc_core::ecma::ast::AssignTarget::Simple(
                swc_core::ecma::ast::SimpleAssignTarget::Ident(swc_core::ecma::ast::BindingIdent {
                    id: ident,
                    type_ann: None,
                }),
            ),
            Expr::Member(member) => swc_core::ecma::ast::AssignTarget::Simple(
                swc_core::ecma::ast::SimpleAssignTarget::Member(member),
            ),
            Expr::Call(_) => {
                // Call expressions can't be assignment targets in JS
                // This typically happens with patterns like *map.entry(k).or_insert(0) += 1
                // TODO: Implement proper entry API translation
                eprintln!(
                    "Warning: Cannot assign to call expression result. This pattern (e.g., *map.entry(k).or_insert(v) += n) is not yet supported."
                );
                swc_core::ecma::ast::AssignTarget::Simple(
                    swc_core::ecma::ast::SimpleAssignTarget::Ident(
                        swc_core::ecma::ast::BindingIdent {
                            id: Ident::new(
                                "__unsupported_assign_target".into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ),
                            type_ann: None,
                        },
                    ),
                )
            }
            _ => {
                // For other expressions, wrap in a simple ident as fallback
                eprintln!("Warning: Unsupported assignment target expression type.");
                swc_core::ecma::ast::AssignTarget::Simple(
                    swc_core::ecma::ast::SimpleAssignTarget::Ident(
                        swc_core::ecma::ast::BindingIdent {
                            id: Ident::new(
                                "__unsupported_assign_target".into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ),
                            type_ann: None,
                        },
                    ),
                )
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
    ) -> Option<Expr> {
        // Pattern: Dereference(MethodCall { receiver: MethodCall { ... entry }, method_name: "or_insert" })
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

        if entry_method != "entry" || entry_args.len() != 1 {
            return None;
        }

        // We have the pattern! Extract components:
        let map_compiled = self.compile_expr(map_expr);
        let key_compiled = self.compile_expr(&entry_args[0]);
        let value_compiled = self.compile_expr(value);

        // Get the default value (or_insert argument, or default value for or_default)
        let default_compiled = if or_insert_method == "or_insert" && !or_insert_args.is_empty() {
            self.compile_expr(&or_insert_args[0])
        } else {
            // or_default uses the type's default value - use 0 as fallback
            Expr::Lit(swc_core::ecma::ast::Lit::Num(swc_core::ecma::ast::Number {
                span: DUMMY_SP,
                value: 0.0,
                raw: None,
            }))
        };

        // Build: map.get(key) ?? default
        let get_call = Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(map_compiled.clone()),
                prop: MemberProp::Ident(IdentName::new("get".into(), DUMMY_SP)),
            }))),
            args: vec![ExprOrSpread {
                spread: None,
                expr: Box::new(key_compiled.clone()),
            }],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        });

        let get_or_default = Expr::Bin(BinExpr {
            span: DUMMY_SP,
            op: BinaryOp::NullishCoalescing,
            left: Box::new(get_call),
            right: Box::new(default_compiled),
        });

        // Wrap get_or_default in parentheses to ensure correct operator precedence
        // Without this: map.get(k) ?? 0 + 1 would be parsed as map.get(k) ?? (0 + 1)
        let get_or_default_paren = Expr::Paren(ParenExpr {
            span: DUMMY_SP,
            expr: Box::new(get_or_default),
        });

        // Build the binary operation: (map.get(key) ?? default) op value
        let binary_op = match op {
            ResolvedAssignOp::Assign => {
                // For plain assign, just use the value directly
                value_compiled.clone()
            }
            ResolvedAssignOp::AddAssign => Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::Add,
                left: Box::new(get_or_default_paren),
                right: Box::new(value_compiled),
            }),
            ResolvedAssignOp::SubAssign => Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::Sub,
                left: Box::new(get_or_default_paren),
                right: Box::new(value_compiled),
            }),
            ResolvedAssignOp::MulAssign => Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::Mul,
                left: Box::new(get_or_default_paren),
                right: Box::new(value_compiled),
            }),
            ResolvedAssignOp::DivAssign => Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::Div,
                left: Box::new(get_or_default_paren),
                right: Box::new(value_compiled),
            }),
            _ => {
                // For other ops, fall back to add (shouldn't happen often)
                Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::Add,
                    left: Box::new(get_or_default_paren),
                    right: Box::new(value_compiled),
                })
            }
        };

        // Build: map.insert(key, computed_value) - using insert since BTreeMap/HashMap use insert, not set
        let set_call = Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(map_compiled),
                prop: MemberProp::Ident(IdentName::new("insert".into(), DUMMY_SP)),
            }))),
            args: vec![
                ExprOrSpread {
                    spread: None,
                    expr: Box::new(key_compiled),
                },
                ExprOrSpread {
                    spread: None,
                    expr: Box::new(binary_op),
                },
            ],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        });

        Some(set_call)
    }
}
