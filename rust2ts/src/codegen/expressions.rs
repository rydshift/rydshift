//! Expression code generation - translates ResolvedExpression to SWC AST

use crate::semantic::{
    EnumVariantKind, ResolvedAssignOp, ResolvedBinaryOp, ResolvedExpression,
    ResolvedExpressionKind, ResolvedLiteral, ResolvedType, ResolvedUnaryOp, SymbolInfo,
};
use convert_case::{Case, Casing};
use swc_common::{SyntaxContext, DUMMY_SP};
use swc_ecma_ast::{
    ArrayLit, ArrowExpr, AssignExpr, AssignOp, BinExpr, BinaryOp, BlockStmt, BlockStmtOrExpr,
    CallExpr, Callee, ComputedPropName, CondExpr, Expr, ExprOrSpread, Ident, IdentName, Lit,
    MemberExpr, MemberProp, Number, ObjectLit, ParenExpr, Pat, PropOrSpread, ReturnStmt, Stmt, Str,
    UnaryExpr, UnaryOp,
};

use super::Codegen;

/// Classification of match expression types for optimal code generation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MatchKind {
    /// Simple enum with all unit variants - switch on value directly
    SimpleEnum,
    /// Complex enum with data variants - switch on .tag
    ComplexEnum,
    /// Result type - switch on .ok (true/false)
    Result,
    /// Option type - use if-else with null checks
    Option,
    /// Literal values - switch on the value
    Literal,
    /// Other patterns - use if-else chain
    Other,
}

impl<'a, 'id> Codegen<'a, 'id> {
    /// Compile a resolved expression into an SWC expression
    pub(crate) fn compile_expr(&self, expr: &ResolvedExpression<'id>) -> Expr {
        match &expr.kind {
            ResolvedExpressionKind::Literal(lit) => self.compile_literal(lit),
            ResolvedExpressionKind::Variable(id) => {
                if let Some(info) = self.module.symbol_table.get(*id) {
                    match info {
                        SymbolInfo::Variable { name, .. } => Expr::Ident(Ident::new(
                            name.to_case(Case::Camel).into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        )),
                        SymbolInfo::Function { name, .. } => Expr::Ident(Ident::new(
                            name.to_case(Case::Camel).into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        )),
                        _ => self.undefined_expr(),
                    }
                } else {
                    self.undefined_expr()
                }
            }
            ResolvedExpressionKind::BinaryOp { op, left, right } => {
                self.compile_binary_op(op, left, right)
            }
            ResolvedExpressionKind::UnaryOp { op, operand } => self.compile_unary_op(op, operand),
            ResolvedExpressionKind::FunctionCall {
                function_id,
                args,
                type_args: _,
            } => self.compile_function_call(*function_id, args),
            ResolvedExpressionKind::MethodCall {
                receiver,
                method_name,
                args,
                type_args: _,
            } => self.compile_method_call(receiver, method_name, args),
            ResolvedExpressionKind::FieldAccess { base, field } => {
                self.compile_field_access(base, field)
            }
            ResolvedExpressionKind::IndexAccess { base, index } => {
                self.compile_index_access(base, index)
            }
            ResolvedExpressionKind::If {
                condition,
                then_block,
                else_block,
            } => self.compile_if_expr(condition, then_block, else_block.as_ref()),
            ResolvedExpressionKind::Match { expression, arms } => {
                self.compile_match_expr(expression, arms)
            }
            ResolvedExpressionKind::Block(block) => self.compile_block_expr(block),
            ResolvedExpressionKind::StructLiteral {
                struct_id,
                fields,
                base: _,
            } => self.compile_struct_literal(*struct_id, fields),
            ResolvedExpressionKind::TupleLiteral(elements) => self.compile_tuple_literal(elements),
            ResolvedExpressionKind::ArrayLiteral(elements) => self.compile_array_literal(elements),
            ResolvedExpressionKind::Closure {
                params,
                body,
                return_type: _,
            } => {
                // For closures, we create an arrow function with parameters
                self.compile_closure(params, body)
            }
            ResolvedExpressionKind::Reference { expression, .. } => {
                // References are transparent in TypeScript
                self.compile_expr(expression)
            }
            ResolvedExpressionKind::Dereference(expr) => {
                // Dereferences are transparent in TypeScript
                self.compile_expr(expr)
            }
            ResolvedExpressionKind::Cast {
                expression,
                target_type: _,
            } => {
                // Type casts - for now just pass through
                self.compile_expr(expression)
            }
            ResolvedExpressionKind::Return(expr) => {
                if let Some(ret_expr) = expr {
                    // Create an IIFE that returns
                    
                    self.compile_expr(ret_expr) // For expression position, we just return the value
                } else {
                    self.undefined_expr()
                }
            }
            ResolvedExpressionKind::Break(_) | ResolvedExpressionKind::Continue => {
                // These are control flow and will be handled at statement level
                self.undefined_expr()
            }
            ResolvedExpressionKind::Loop { block, label: _ } => self.compile_loop_expr(block),
            ResolvedExpressionKind::While {
                condition,
                block,
                label: _,
            } => self.compile_while_expr(condition, block),
            ResolvedExpressionKind::For {
                pattern,
                iterator,
                block,
                label: _,
            } => self.compile_for_expr(pattern, iterator, block),
            ResolvedExpressionKind::Assign { target, op, value } => {
                self.compile_assign(target, op, value)
            }
            ResolvedExpressionKind::MacroCall {
                name,
                format_string,
                args,
            } => self.compile_macro_call(name, format_string.as_deref(), args),
            ResolvedExpressionKind::TupleStructLiteral {
                struct_id: _,
                struct_name,
                fields,
            } => self.compile_tuple_struct_literal(struct_name, fields),
            ResolvedExpressionKind::EnumVariantLiteral {
                enum_id: _,
                enum_name: _,
                variant_name,
                variant_kind,
            } => self.compile_enum_variant_literal(variant_name, variant_kind),
            ResolvedExpressionKind::StdTypeConstructor {
                type_name,
                method_name,
                args,
            } => self.compile_std_type_constructor(type_name, method_name, args),
            ResolvedExpressionKind::PreludeEnumVariant {
                enum_name,
                variant_name,
                args,
            } => self.compile_prelude_enum_variant(enum_name, variant_name, args),
        }
    }

    /// Compile prelude enum variants (Some, None, Ok, Err)
    fn compile_prelude_enum_variant(
        &self,
        enum_name: &str,
        variant_name: &str,
        args: &[ResolvedExpression<'id>],
    ) -> Expr {
        match (enum_name, variant_name) {
            // Some(value) -> value (in TS, we use T | null for Option<T>)
            ("Option", "Some") => {
                if let Some(arg) = args.first() {
                    self.compile_expr(arg)
                } else {
                    self.undefined_expr()
                }
            }
            // None -> null
            ("Option", "None") => {
                Expr::Lit(Lit::Null(swc_ecma_ast::Null { span: DUMMY_SP }))
            }
            // Ok(value) -> ({ ok: true, value: value })
            // Wrapped in parens to prevent misinterpretation as a block in arrow functions
            ("Result", "Ok") => {
                let value_expr = if let Some(arg) = args.first() {
                    self.compile_expr(arg)
                } else {
                    self.undefined_expr()
                };
                let props = vec![
                    PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                        swc_ecma_ast::KeyValueProp {
                            key: swc_ecma_ast::PropName::Ident(IdentName::new("ok".into(), DUMMY_SP)),
                            value: Box::new(Expr::Lit(Lit::Bool(swc_ecma_ast::Bool {
                                span: DUMMY_SP,
                                value: true,
                            }))),
                        },
                    ))),
                    PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                        swc_ecma_ast::KeyValueProp {
                            key: swc_ecma_ast::PropName::Ident(IdentName::new("value".into(), DUMMY_SP)),
                            value: Box::new(value_expr),
                        },
                    ))),
                ];
                // Wrap in parentheses to ensure it's parsed as an object literal, not a block
                Expr::Paren(ParenExpr {
                    span: DUMMY_SP,
                    expr: Box::new(Expr::Object(ObjectLit {
                        span: DUMMY_SP,
                        props,
                    })),
                })
            }
            // Err(error) -> ({ ok: false, error: error })
            // Wrapped in parens to prevent misinterpretation as a block in arrow functions
            ("Result", "Err") => {
                let error_expr = if let Some(arg) = args.first() {
                    self.compile_expr(arg)
                } else {
                    self.undefined_expr()
                };
                let props = vec![
                    PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                        swc_ecma_ast::KeyValueProp {
                            key: swc_ecma_ast::PropName::Ident(IdentName::new("ok".into(), DUMMY_SP)),
                            value: Box::new(Expr::Lit(Lit::Bool(swc_ecma_ast::Bool {
                                span: DUMMY_SP,
                                value: false,
                            }))),
                        },
                    ))),
                    PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                        swc_ecma_ast::KeyValueProp {
                            key: swc_ecma_ast::PropName::Ident(IdentName::new("error".into(), DUMMY_SP)),
                            value: Box::new(error_expr),
                        },
                    ))),
                ];
                // Wrap in parentheses to ensure it's parsed as an object literal, not a block
                Expr::Paren(ParenExpr {
                    span: DUMMY_SP,
                    expr: Box::new(Expr::Object(ObjectLit {
                        span: DUMMY_SP,
                        props,
                    })),
                })
            }
            // Default fallback
            _ => self.undefined_expr(),
        }
    }

    fn compile_assign(
        &self,
        target: &ResolvedExpression<'id>,
        op: &ResolvedAssignOp,
        value: &ResolvedExpression<'id>,
    ) -> Expr {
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
    fn expr_to_assign_target(&self, expr: Expr) -> swc_ecma_ast::AssignTarget {
        match expr {
            Expr::Ident(ident) => {
                swc_ecma_ast::AssignTarget::Simple(swc_ecma_ast::SimpleAssignTarget::Ident(
                    swc_ecma_ast::BindingIdent {
                        id: ident,
                        type_ann: None,
                    },
                ))
            }
            Expr::Member(member) => {
                swc_ecma_ast::AssignTarget::Simple(swc_ecma_ast::SimpleAssignTarget::Member(
                    member,
                ))
            }
            _ => {
                // For other expressions, wrap in a simple ident as fallback
                swc_ecma_ast::AssignTarget::Simple(swc_ecma_ast::SimpleAssignTarget::Ident(
                    swc_ecma_ast::BindingIdent {
                        id: Ident::new("_".into(), DUMMY_SP, SyntaxContext::empty()),
                        type_ann: None,
                    },
                ))
            }
        }
    }

    fn compile_literal(&self, lit: &ResolvedLiteral) -> Expr {
        match lit {
            ResolvedLiteral::String(s) => Expr::Lit(Lit::Str(Str {
                span: DUMMY_SP,
                value: s.clone().into(),
                raw: None,
            })),
            ResolvedLiteral::Char(c) => Expr::Lit(Lit::Str(Str {
                span: DUMMY_SP,
                value: c.to_string().into(),
                raw: None,
            })),
            ResolvedLiteral::Number(n) => {
                let value: f64 = n.parse().unwrap_or(0.0);
                Expr::Lit(Lit::Num(Number {
                    span: DUMMY_SP,
                    value,
                    raw: Some(n.clone().into()),
                }))
            }
            ResolvedLiteral::BigInt(n) => {
                // For BigInt, use BigInt() constructor
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Ident(Ident::new(
                        "BigInt".into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    )))),
                    args: vec![ExprOrSpread {
                        spread: None,
                        expr: Box::new(Expr::Lit(Lit::Str(Str {
                            span: DUMMY_SP,
                            value: n.clone().into(),
                            raw: None,
                        }))),
                    }],
                    type_args: None,
                    ctxt: SyntaxContext::empty(),
                })
            }
            ResolvedLiteral::Bool(b) => Expr::Lit(Lit::Bool(swc_ecma_ast::Bool {
                span: DUMMY_SP,
                value: *b,
            })),
            ResolvedLiteral::Unit => self.undefined_expr(),
            ResolvedLiteral::Null => Expr::Lit(Lit::Null(swc_ecma_ast::Null { span: DUMMY_SP })),
        }
    }

    fn compile_binary_op(
        &self,
        op: &ResolvedBinaryOp,
        left: &ResolvedExpression<'id>,
        right: &ResolvedExpression<'id>,
    ) -> Expr {
        let left_expr = Box::new(self.compile_expr(left));
        let right_expr = Box::new(self.compile_expr(right));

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

    fn compile_unary_op(&self, op: &ResolvedUnaryOp, operand: &ResolvedExpression<'id>) -> Expr {
        let operand_expr = Box::new(self.compile_expr(operand));

        let unary_op = match op {
            ResolvedUnaryOp::Neg => UnaryOp::Minus,
            ResolvedUnaryOp::Not => UnaryOp::Bang,
        };

        Expr::Unary(UnaryExpr {
            span: DUMMY_SP,
            op: unary_op,
            arg: operand_expr,
        })
    }

    fn compile_function_call(
        &self,
        function_id: crate::semantic::SymbolId,
        args: &[ResolvedExpression<'id>],
    ) -> Expr {
        let (func_name, owner_type) = if let Some(info) = self.module.symbol_table.get(function_id)
        {
            match info {
                SymbolInfo::Function {
                    name, owner_type, ..
                } => {
                    let escaped_name = escape_reserved_word(name);
                    (escaped_name, owner_type.clone())
                }
                _ => ("unknownFunction".to_string(), None),
            }
        } else {
            ("unknownFunction".to_string(), None)
        };

        // If the function belongs to a type (impl method), generate Namespace.method()
        let callee = if let Some(type_name) = owner_type {
            // Generate: TypeName.methodName
            Callee::Expr(Box::new(Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(Expr::Ident(Ident::new(
                    type_name.into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                prop: MemberProp::Ident(IdentName::new(func_name.into(), DUMMY_SP)),
            })))
        } else {
            // Standalone function - just use the name
            Callee::Expr(Box::new(Expr::Ident(Ident::new(
                func_name.to_case(Case::Camel).into(),
                DUMMY_SP,
                SyntaxContext::empty(),
            ))))
        };

        let compiled_args: Vec<ExprOrSpread> = args
            .iter()
            .map(|arg| ExprOrSpread {
                spread: None,
                expr: Box::new(self.compile_expr(arg)),
            })
            .collect();

        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee,
            args: compiled_args,
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    fn compile_method_call(
        &self,
        receiver: &ResolvedExpression<'id>,
        method_name: &str,
        args: &[ResolvedExpression<'id>],
    ) -> Expr {
        let receiver_expr = self.compile_expr(receiver);
        let compiled_args: Vec<ExprOrSpread> = args
            .iter()
            .map(|arg| ExprOrSpread {
                spread: None,
                expr: Box::new(self.compile_expr(arg)),
            })
            .collect();

        // Check if this is a user-defined method on a struct/enum
        // If so, we need to use the namespace pattern: TypeName.methodName(self, args)
        // First try with the receiver's type if known
        if let Some(type_name) = self.get_user_defined_type_name(&receiver.resolved_type) {
            if self.is_user_defined_method(&type_name, method_name) {
                return self.namespace_method_call(&type_name, method_name, receiver_expr, compiled_args);
            }
        }
        // Fallback: check if there's any user-defined method with this name
        // This handles cases where the receiver type is Unknown but the method exists
        if let Some(owner_type) = self.find_method_owner_type(method_name) {
            return self.namespace_method_call(&owner_type, method_name, receiver_expr, compiled_args);
        }

        // Handle Rust-to-TypeScript method mappings
        match method_name {
            // Iterator methods that are pass-through
            "iter" | "into_iter" | "collect" => receiver_expr,

            // enumerate() -> .map((v, i) => [i, v]) to produce [index, value] tuples
            "enumerate" => {
                // Create arrow function: (v, i) => [i, v]
                let arrow = Expr::Arrow(ArrowExpr {
                    span: DUMMY_SP,
                    params: vec![
                        Pat::Ident(swc_ecma_ast::BindingIdent {
                            id: Ident::new("__v".into(), DUMMY_SP, SyntaxContext::empty()),
                            type_ann: None,
                        }),
                        Pat::Ident(swc_ecma_ast::BindingIdent {
                            id: Ident::new("__i".into(), DUMMY_SP, SyntaxContext::empty()),
                            type_ann: None,
                        }),
                    ],
                    body: Box::new(BlockStmtOrExpr::Expr(Box::new(Expr::Array(ArrayLit {
                        span: DUMMY_SP,
                        elems: vec![
                            Some(ExprOrSpread {
                                spread: None,
                                expr: Box::new(Expr::Ident(Ident::new("__i".into(), DUMMY_SP, SyntaxContext::empty()))),
                            }),
                            Some(ExprOrSpread {
                                spread: None,
                                expr: Box::new(Expr::Ident(Ident::new("__v".into(), DUMMY_SP, SyntaxContext::empty()))),
                            }),
                        ],
                    })))),
                    is_async: false,
                    is_generator: false,
                    type_params: None,
                    return_type: None,
                    ctxt: SyntaxContext::empty(),
                });
                self.member_call(receiver_expr, "map", vec![ExprOrSpread {
                    spread: None,
                    expr: Box::new(arrow),
                }])
            }

            // cloned() and copied() - just pass through (no-op in JS, copies happen by value)
            "cloned" | "copied" => receiver_expr,

            // sum() -> .reduce((a, b) => a + b, 0)
            "sum" => {
                let reducer = Expr::Arrow(ArrowExpr {
                    span: DUMMY_SP,
                    params: vec![
                        Pat::Ident(swc_ecma_ast::BindingIdent {
                            id: Ident::new("__a".into(), DUMMY_SP, SyntaxContext::empty()),
                            type_ann: None,
                        }),
                        Pat::Ident(swc_ecma_ast::BindingIdent {
                            id: Ident::new("__b".into(), DUMMY_SP, SyntaxContext::empty()),
                            type_ann: None,
                        }),
                    ],
                    body: Box::new(BlockStmtOrExpr::Expr(Box::new(Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::Add,
                        left: Box::new(Expr::Ident(Ident::new("__a".into(), DUMMY_SP, SyntaxContext::empty()))),
                        right: Box::new(Expr::Ident(Ident::new("__b".into(), DUMMY_SP, SyntaxContext::empty()))),
                    })))),
                    is_async: false,
                    is_generator: false,
                    type_params: None,
                    return_type: None,
                    ctxt: SyntaxContext::empty(),
                });
                self.member_call(receiver_expr, "reduce", vec![
                    ExprOrSpread {
                        spread: None,
                        expr: Box::new(reducer),
                    },
                    ExprOrSpread {
                        spread: None,
                        expr: Box::new(Expr::Lit(Lit::Num(Number {
                            span: DUMMY_SP,
                            value: 0.0,
                            raw: None,
                        }))),
                    },
                ])
            }

            // Methods with different names or behaviors
            "len" => Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(receiver_expr),
                prop: MemberProp::Ident(IdentName::new("length".into(), DUMMY_SP)),
            }),

            "is_some" => Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::NotEqEq,
                left: Box::new(receiver_expr),
                right: Box::new(Expr::Lit(Lit::Null(swc_ecma_ast::Null { span: DUMMY_SP }))),
            }),

            "is_none" => Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::EqEqEq,
                left: Box::new(receiver_expr),
                right: Box::new(Expr::Lit(Lit::Null(swc_ecma_ast::Null { span: DUMMY_SP }))),
            }),

            "is_empty" => Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::EqEqEq,
                left: Box::new(Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(receiver_expr),
                    prop: MemberProp::Ident(IdentName::new("length".into(), DUMMY_SP)),
                })),
                right: Box::new(Expr::Lit(Lit::Num(Number {
                    span: DUMMY_SP,
                    value: 0.0,
                    raw: None,
                }))),
            }),

            "to_string" | "into" | "from" => receiver_expr, // Type conversions are implicit in TS

            "clone" => Expr::Call(CallExpr {
                span: DUMMY_SP,
                callee: Callee::Expr(Box::new(Expr::Ident(Ident::new(
                    "structuredClone".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                )))),
                args: vec![ExprOrSpread {
                    spread: None,
                    expr: Box::new(receiver_expr),
                }],
                type_args: None,
                ctxt: SyntaxContext::empty(),
            }),

            "unwrap" => receiver_expr, // In TS, we assume it's not null

            "unwrap_or" if compiled_args.len() == 1 => {
                // receiver ?? default
                Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::NullishCoalescing,
                    left: Box::new(receiver_expr),
                    right: compiled_args[0].expr.clone(),
                })
            }

            // String methods
            "to_lowercase" => self.member_call(receiver_expr, "toLowerCase", vec![]),
            "to_uppercase" => self.member_call(receiver_expr, "toUpperCase", vec![]),
            "trim" => self.member_call(receiver_expr, "trim", vec![]),
            "trim_start" => self.member_call(receiver_expr, "trimStart", vec![]),
            "trim_end" => self.member_call(receiver_expr, "trimEnd", vec![]),
            "starts_with" => self.member_call(receiver_expr, "startsWith", compiled_args),
            "ends_with" => self.member_call(receiver_expr, "endsWith", compiled_args),
            "contains" => self.member_call(receiver_expr, "includes", compiled_args),
            "replace" => self.member_call(receiver_expr, "replace", compiled_args),
            "split" => self.member_call(receiver_expr, "split", compiled_args),
            "chars" => self.member_call(receiver_expr, "split", vec![ExprOrSpread {
                spread: None,
                expr: Box::new(Expr::Lit(Lit::Str(Str {
                    span: DUMMY_SP,
                    value: "".into(),
                    raw: None,
                }))),
            }]),

            // Array methods
            "push" => self.member_call(receiver_expr, "push", compiled_args),
            "pop" => self.member_call(receiver_expr, "pop", vec![]),
            "map" => self.member_call(receiver_expr, "map", compiled_args),
            "filter" => self.member_call(receiver_expr, "filter", compiled_args),
            "find" => self.member_call(receiver_expr, "find", compiled_args),
            "for_each" => self.member_call(receiver_expr, "forEach", compiled_args),
            "any" => self.member_call(receiver_expr, "some", compiled_args),
            "all" => self.member_call(receiver_expr, "every", compiled_args),
            "reverse" => self.member_call(receiver_expr, "reverse", vec![]),
            "sort" => self.member_call(receiver_expr, "sort", compiled_args),
            "join" => self.member_call(receiver_expr, "join", compiled_args),
            "concat" | "chain" => self.member_call(receiver_expr, "concat", compiled_args),
            "flatten" => self.member_call(receiver_expr, "flat", vec![]),

            // fold -> reduce (swap args)
            "fold" if compiled_args.len() == 2 => {
                self.member_call(receiver_expr, "reduce", vec![
                    compiled_args[1].clone(),
                    compiled_args[0].clone(),
                ])
            }

            // take/skip
            "take" if compiled_args.len() == 1 => {
                self.member_call(receiver_expr, "slice", vec![
                    ExprOrSpread {
                        spread: None,
                        expr: Box::new(Expr::Lit(Lit::Num(Number {
                            span: DUMMY_SP,
                            value: 0.0,
                            raw: None,
                        }))),
                    },
                    compiled_args[0].clone(),
                ])
            }
            "skip" => self.member_call(receiver_expr, "slice", compiled_args),

            // Set methods - Rust uses .insert() but JS Set uses .add()
            "insert" if compiled_args.len() == 1 => {
                // For Set: set.insert(value) -> set.add(value)
                // For Map: map.insert(key, value) -> map.set(key, value)
                // With 1 arg, assume it's a Set
                self.member_call(receiver_expr, "add", compiled_args)
            }
            "insert" if compiled_args.len() == 2 => {
                // Map: map.insert(key, value) -> map.set(key, value)
                self.member_call(receiver_expr, "set", compiled_args)
            }

            // Map contains_key method (contains is already handled above as includes for strings/arrays)
            "contains_key" => self.member_call(receiver_expr, "has", compiled_args),

            // Map get method - in Rust returns Option, needs special handling
            "get" if compiled_args.len() == 1 => self.member_call(receiver_expr, "get", compiled_args),

            // Remove from set/map
            "remove" => self.member_call(receiver_expr, "delete", compiled_args),

            // Clear collection
            "clear" => self.member_call(receiver_expr, "clear", vec![]),

            // VecDeque methods
            "push_front" => self.member_call(receiver_expr, "unshift", compiled_args),
            "push_back" => self.member_call(receiver_expr, "push", compiled_args),
            "pop_front" => self.member_call(receiver_expr, "shift", vec![]),
            "pop_back" => self.member_call(receiver_expr, "pop", vec![]),

            // Math methods
            "sqrt" => self.static_math_call("sqrt", receiver_expr),
            "abs" => self.static_math_call("abs", receiver_expr),
            "floor" => self.static_math_call("floor", receiver_expr),
            "ceil" => self.static_math_call("ceil", receiver_expr),
            "round" => self.static_math_call("round", receiver_expr),
            "sin" => self.static_math_call("sin", receiver_expr),
            "cos" => self.static_math_call("cos", receiver_expr),
            "tan" => self.static_math_call("tan", receiver_expr),
            "ln" => self.static_math_call("log", receiver_expr),
            "log10" => self.static_math_call("log10", receiver_expr),
            "exp" => self.static_math_call("exp", receiver_expr),
            "powi" | "powf" | "pow" if compiled_args.len() == 1 => {
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(Ident::new(
                            "Math".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        prop: MemberProp::Ident(IdentName::new("pow".into(), DUMMY_SP)),
                    }))),
                    args: vec![
                        ExprOrSpread {
                            spread: None,
                            expr: Box::new(receiver_expr),
                        },
                        compiled_args[0].clone(),
                    ],
                    type_args: None,
                    ctxt: SyntaxContext::empty(),
                })
            }

            // Time-related methods
            // duration_since(other) -> (receiver - other) for Date/Instant
            "duration_since" if compiled_args.len() == 1 => {
                // receiver.getTime() - arg.getTime() (returns milliseconds)
                Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::Sub,
                    left: Box::new(self.member_call(receiver_expr, "getTime", vec![])),
                    right: Box::new(self.member_call(
                        *compiled_args[0].expr.clone(),
                        "getTime",
                        vec![],
                    )),
                })
            }

            // elapsed() -> Date.now() - receiver.getTime()
            "elapsed" => Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::Sub,
                left: Box::new(Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(Ident::new(
                            "Date".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        prop: MemberProp::Ident(IdentName::new("now".into(), DUMMY_SP)),
                    }))),
                    args: vec![],
                    type_args: None,
                    ctxt: SyntaxContext::empty(),
                })),
                right: Box::new(receiver_expr),
            }),

            // as_secs() -> Math.floor(receiver / 1000) (convert ms to seconds)
            "as_secs" => Expr::Call(CallExpr {
                span: DUMMY_SP,
                callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(Expr::Ident(Ident::new(
                        "Math".into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ))),
                    prop: MemberProp::Ident(IdentName::new("floor".into(), DUMMY_SP)),
                }))),
                args: vec![ExprOrSpread {
                    spread: None,
                    expr: Box::new(Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::Div,
                        // Wrap in parentheses to ensure correct precedence
                        left: Box::new(Expr::Paren(swc_ecma_ast::ParenExpr {
                            span: DUMMY_SP,
                            expr: Box::new(receiver_expr),
                        })),
                        right: Box::new(Expr::Lit(Lit::Num(Number {
                            span: DUMMY_SP,
                            value: 1000.0,
                            raw: None,
                        }))),
                    })),
                }],
                type_args: None,
                ctxt: SyntaxContext::empty(),
            }),

            // as_millis() -> receiver (already in ms)
            "as_millis" => receiver_expr,

            // as_micros() -> receiver * 1000
            "as_micros" => Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::Mul,
                left: Box::new(receiver_expr),
                right: Box::new(Expr::Lit(Lit::Num(Number {
                    span: DUMMY_SP,
                    value: 1000.0,
                    raw: None,
                }))),
            }),

            // as_nanos() -> receiver * 1000000
            "as_nanos" => Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::Mul,
                left: Box::new(receiver_expr),
                right: Box::new(Expr::Lit(Lit::Num(Number {
                    span: DUMMY_SP,
                    value: 1000000.0,
                    raw: None,
                }))),
            }),

            // Default: convert to camelCase and call
            _ => {
                let ts_method_name = method_name.to_case(Case::Camel);
                self.member_call(receiver_expr, &ts_method_name, compiled_args)
            }
        }
    }

    fn member_call(&self, receiver: Expr, method: &str, args: Vec<ExprOrSpread>) -> Expr {
        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(receiver),
                prop: MemberProp::Ident(IdentName::new(method.into(), DUMMY_SP)),
            }))),
            args,
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    fn static_math_call(&self, method: &str, arg: Expr) -> Expr {
        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(Expr::Ident(Ident::new(
                    "Math".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                prop: MemberProp::Ident(IdentName::new(method.into(), DUMMY_SP)),
            }))),
            args: vec![ExprOrSpread {
                spread: None,
                expr: Box::new(arg),
            }],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    fn compile_field_access(&self, base: &ResolvedExpression<'id>, field_name: &str) -> Expr {
        let base_expr = self.compile_expr(base);

        // Check if field_name is a numeric index (tuple access like .0, .1)
        if let Ok(index) = field_name.parse::<usize>() {
            // Use bracket notation for numeric indices: tuple[0] instead of tuple.0
            Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(base_expr),
                prop: MemberProp::Computed(swc_ecma_ast::ComputedPropName {
                    span: DUMMY_SP,
                    expr: Box::new(Expr::Lit(Lit::Num(Number {
                        span: DUMMY_SP,
                        value: index as f64,
                        raw: None,
                    }))),
                }),
            })
        } else {
            // Use dot notation for named fields
            Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(base_expr),
                prop: MemberProp::Ident(IdentName::new(
                    field_name.to_case(Case::Camel).into(),
                    DUMMY_SP,
                )),
            })
        }
    }

    fn compile_index_access(
        &self,
        base: &ResolvedExpression<'id>,
        index: &ResolvedExpression<'id>,
    ) -> Expr {
        let base_expr = self.compile_expr(base);
        let index_expr = self.compile_expr(index);
        Expr::Member(MemberExpr {
            span: DUMMY_SP,
            obj: Box::new(base_expr),
            prop: MemberProp::Computed(swc_ecma_ast::ComputedPropName {
                span: DUMMY_SP,
                expr: Box::new(index_expr),
            }),
        })
    }

    fn compile_if_expr(
        &self,
        condition: &ResolvedExpression<'id>,
        then_block: &crate::semantic::ResolvedBlock<'id>,
        else_block: Option<&crate::semantic::ResolvedBlock<'id>>,
    ) -> Expr {
        let cond = Box::new(self.compile_expr(condition));
        let cons = Box::new(self.compile_block_value(then_block));
        let alt = if let Some(else_b) = else_block {
            Box::new(self.compile_block_value(else_b))
        } else {
            Box::new(self.undefined_expr())
        };

        Expr::Cond(CondExpr {
            span: DUMMY_SP,
            test: cond,
            cons,
            alt,
        })
    }

    fn compile_block_value(&self, block: &crate::semantic::ResolvedBlock<'id>) -> Expr {
        // If the block has statements, wrap in an IIFE to execute them
        if !block.statements.is_empty() {
            // Build IIFE: (() => { statements...; return tail; })()
            let mut stmts: Vec<Stmt> = block
                .statements
                .iter()
                .flat_map(|stmt| self.compile_stmt(stmt))
                .collect();

            // Add return statement for tail expression
            if let Some(tail) = &block.tail_expression {
                stmts.push(Stmt::Return(ReturnStmt {
                    span: DUMMY_SP,
                    arg: Some(Box::new(self.compile_expr(tail))),
                }));
            }

            // Wrap in IIFE
            Expr::Call(CallExpr {
                span: DUMMY_SP,
                callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                    span: DUMMY_SP,
                    expr: Box::new(Expr::Arrow(ArrowExpr {
                        span: DUMMY_SP,
                        params: vec![],
                        body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                            span: DUMMY_SP,
                            stmts,
                            ctxt: SyntaxContext::empty(),
                        })),
                        is_async: false,
                        is_generator: false,
                        type_params: None,
                        return_type: None,
                        ctxt: SyntaxContext::empty(),
                    })),
                }))),
                args: vec![],
                type_args: None,
                ctxt: SyntaxContext::empty(),
            })
        } else if let Some(tail) = &block.tail_expression {
            self.compile_expr(tail)
        } else {
            self.undefined_expr()
        }
    }

    fn compile_match_expr(
        &self,
        scrutinee: &ResolvedExpression<'id>,
        arms: &[crate::semantic::ResolvedMatchArm<'id>],
    ) -> Expr {
        // Determine match type and compile appropriately
        let match_kind = self.determine_match_kind(arms);

        match match_kind {
            MatchKind::SimpleEnum => self.compile_match_as_switch_simple(scrutinee, arms),
            MatchKind::ComplexEnum => self.compile_match_as_switch_tag(scrutinee, arms),
            MatchKind::Result => self.compile_match_as_switch_result(scrutinee, arms),
            MatchKind::Option => self.compile_match_as_switch_option(scrutinee, arms),
            MatchKind::Literal => self.compile_match_as_switch_literal(scrutinee, arms),
            MatchKind::Other => self.compile_match_as_if_chain(scrutinee, arms),
        }
    }

    /// Determine what kind of match this is for optimal code generation
    fn determine_match_kind(&self, arms: &[crate::semantic::ResolvedMatchArm<'id>]) -> MatchKind {
        use crate::semantic::ResolvedPattern;

        // Check first arm to determine pattern type
        if let Some(first_arm) = arms.first() {
            match &first_arm.pattern {
                ResolvedPattern::EnumVariant { enum_name, .. } => {
                    if enum_name == "Option" {
                        return MatchKind::Option;
                    }
                    if enum_name == "Result" {
                        return MatchKind::Result;
                    }
                    // Check if this enum is simple (all unit variants)
                    if self.is_simple_enum_match(arms) {
                        return MatchKind::SimpleEnum;
                    }
                    return MatchKind::ComplexEnum;
                }
                ResolvedPattern::Literal(_) => return MatchKind::Literal,
                _ => {}
            }
        }
        MatchKind::Other
    }

    /// Check if all arms match simple (unit) enum variants
    fn is_simple_enum_match(&self, arms: &[crate::semantic::ResolvedMatchArm<'id>]) -> bool {
        use crate::semantic::{EnumVariantPattern, ResolvedPattern};

        arms.iter().all(|arm| {
            matches!(
                &arm.pattern,
                ResolvedPattern::EnumVariant {
                    variant_pattern: EnumVariantPattern::Unit,
                    ..
                } | ResolvedPattern::Wildcard
                  | ResolvedPattern::Identifier { .. }
            )
        })
    }

    /// Compile match as switch statement for simple enums (unit variants only)
    /// switch (value) { case "Variant1": ...; case "Variant2": ...; }
    fn compile_match_as_switch_simple(
        &self,
        scrutinee: &ResolvedExpression<'id>,
        arms: &[crate::semantic::ResolvedMatchArm<'id>],
    ) -> Expr {
        use crate::semantic::ResolvedPattern;

        let scrutinee_expr = self.compile_expr(scrutinee);
        let mut cases: Vec<swc_ecma_ast::SwitchCase> = vec![];
        let mut default_stmts: Option<Vec<Stmt>> = None;

        for arm in arms {
            let body_expr = self.compile_expr(&arm.body);
            let body_stmts = vec![Stmt::Return(ReturnStmt {
                span: DUMMY_SP,
                arg: Some(Box::new(body_expr)),
            })];

            match &arm.pattern {
                ResolvedPattern::EnumVariant { variant_name, .. } => {
                    cases.push(self.make_switch_case(
                        Some(Box::new(Expr::Lit(Lit::Str(Str {
                            span: DUMMY_SP,
                            value: variant_name.clone().into(),
                            raw: None,
                        })))),
                        body_stmts,
                    ));
                }
                ResolvedPattern::Wildcard | ResolvedPattern::Identifier { .. } => {
                    default_stmts = Some(body_stmts);
                }
                _ => {}
            }
        }

        // Add default case if present
        if let Some(stmts) = default_stmts {
            cases.push(self.make_switch_case(None, stmts));
        }

        self.wrap_switch_in_iife(scrutinee_expr, cases)
    }

    /// Compile match as switch on .tag for complex enums
    /// switch (value.tag) { case "Variant1": { const {...} = value; ...; } }
    fn compile_match_as_switch_tag(
        &self,
        scrutinee: &ResolvedExpression<'id>,
        arms: &[crate::semantic::ResolvedMatchArm<'id>],
    ) -> Expr {
        use crate::semantic::ResolvedPattern;

        let scrutinee_expr = self.compile_expr(scrutinee);
        let temp_var = Ident::new("__match".into(), DUMMY_SP, SyntaxContext::empty());

        // Group arms by variant name
        let mut variant_arms: std::collections::HashMap<String, Vec<&crate::semantic::ResolvedMatchArm<'id>>> =
            std::collections::HashMap::new();
        let mut wildcard_arm: Option<&crate::semantic::ResolvedMatchArm<'id>> = None;

        for arm in arms {
            match &arm.pattern {
                ResolvedPattern::EnumVariant { variant_name, .. } => {
                    variant_arms
                        .entry(variant_name.clone())
                        .or_default()
                        .push(arm);
                }
                ResolvedPattern::Wildcard | ResolvedPattern::Identifier { .. } => {
                    wildcard_arm = Some(arm);
                }
                _ => {}
            }
        }

        let mut cases: Vec<swc_ecma_ast::SwitchCase> = vec![];

        // Process arms in original order to preserve match semantics
        let mut processed_variants: std::collections::HashSet<String> = std::collections::HashSet::new();

        for arm in arms {
            if let ResolvedPattern::EnumVariant { variant_name, .. } = &arm.pattern {
                if processed_variants.contains(variant_name) {
                    continue;
                }
                processed_variants.insert(variant_name.clone());

                let variant_arms_list = variant_arms.get(variant_name).unwrap();
                let case_stmts = self.compile_variant_case_body(variant_arms_list, &temp_var);

                cases.push(self.make_switch_case(
                    Some(Box::new(Expr::Lit(Lit::Str(Str {
                        span: DUMMY_SP,
                        value: variant_name.clone().into(),
                        raw: None,
                    })))),
                    case_stmts,
                ));
            }
        }

        // Add default case if there's a wildcard
        if let Some(arm) = wildcard_arm {
            let body_expr = self.compile_expr(&arm.body);
            cases.push(self.make_switch_case(
                None,
                vec![Stmt::Return(ReturnStmt {
                    span: DUMMY_SP,
                    arg: Some(Box::new(body_expr)),
                })],
            ));
        }

        // Build: const __match = scrutinee; switch (__match.tag) { ... }
        let tag_access = Expr::Member(MemberExpr {
            span: DUMMY_SP,
            obj: Box::new(Expr::Ident(temp_var.clone())),
            prop: MemberProp::Ident(IdentName::new("tag".into(), DUMMY_SP)),
        });

        self.wrap_switch_in_iife_with_binding(scrutinee_expr, temp_var, tag_access, cases)
    }

    /// Compile match as switch on .ok for Result types
    /// switch (value.ok) { case true: ...; case false: ...; }
    fn compile_match_as_switch_result(
        &self,
        scrutinee: &ResolvedExpression<'id>,
        arms: &[crate::semantic::ResolvedMatchArm<'id>],
    ) -> Expr {
        use crate::semantic::ResolvedPattern;

        let scrutinee_expr = self.compile_expr(scrutinee);
        let temp_var = Ident::new("__match".into(), DUMMY_SP, SyntaxContext::empty());

        let mut ok_arms: Vec<&crate::semantic::ResolvedMatchArm<'id>> = vec![];
        let mut err_arms: Vec<&crate::semantic::ResolvedMatchArm<'id>> = vec![];

        for arm in arms {
            if let ResolvedPattern::EnumVariant { variant_name, .. } = &arm.pattern {
                if variant_name == "Ok" {
                    ok_arms.push(arm);
                } else if variant_name == "Err" {
                    err_arms.push(arm);
                }
            }
        }

        let mut cases: Vec<swc_ecma_ast::SwitchCase> = vec![];

        // case true (Ok)
        if !ok_arms.is_empty() {
            let case_stmts = self.compile_variant_case_body(&ok_arms, &temp_var);
            cases.push(self.make_switch_case(
                Some(Box::new(Expr::Lit(Lit::Bool(swc_ecma_ast::Bool {
                    span: DUMMY_SP,
                    value: true,
                })))),
                case_stmts,
            ));
        }

        // case false (Err)
        if !err_arms.is_empty() {
            let case_stmts = self.compile_variant_case_body(&err_arms, &temp_var);
            cases.push(self.make_switch_case(
                Some(Box::new(Expr::Lit(Lit::Bool(swc_ecma_ast::Bool {
                    span: DUMMY_SP,
                    value: false,
                })))),
                case_stmts,
            ));
        }

        // Build: const __match = scrutinee; switch (__match.ok) { ... }
        let ok_access = Expr::Member(MemberExpr {
            span: DUMMY_SP,
            obj: Box::new(Expr::Ident(temp_var.clone())),
            prop: MemberProp::Ident(IdentName::new("ok".into(), DUMMY_SP)),
        });

        self.wrap_switch_in_iife_with_binding(scrutinee_expr, temp_var, ok_access, cases)
    }

    /// Compile match for Option as if-else (Some/None with null checks)
    fn compile_match_as_switch_option(
        &self,
        scrutinee: &ResolvedExpression<'id>,
        arms: &[crate::semantic::ResolvedMatchArm<'id>],
    ) -> Expr {
        // Option is represented as T | null, so we use if-else with null checks
        self.compile_match_as_if_chain(scrutinee, arms)
    }

    /// Compile match as switch for literal values
    fn compile_match_as_switch_literal(
        &self,
        scrutinee: &ResolvedExpression<'id>,
        arms: &[crate::semantic::ResolvedMatchArm<'id>],
    ) -> Expr {
        use crate::semantic::ResolvedPattern;

        let scrutinee_expr = self.compile_expr(scrutinee);
        let mut cases: Vec<swc_ecma_ast::SwitchCase> = vec![];
        let mut default_stmts: Option<Vec<Stmt>> = None;

        for arm in arms {
            let body_expr = self.compile_expr(&arm.body);
            let body_stmts = vec![Stmt::Return(ReturnStmt {
                span: DUMMY_SP,
                arg: Some(Box::new(body_expr)),
            })];

            match &arm.pattern {
                ResolvedPattern::Literal(lit) => {
                    let lit_expr = self.compile_literal(lit);
                    cases.push(self.make_switch_case(
                        Some(Box::new(lit_expr)),
                        body_stmts,
                    ));
                }
                ResolvedPattern::Wildcard | ResolvedPattern::Identifier { .. } => {
                    default_stmts = Some(body_stmts);
                }
                _ => {}
            }
        }

        if let Some(stmts) = default_stmts {
            cases.push(self.make_switch_case(None, stmts));
        }

        self.wrap_switch_in_iife(scrutinee_expr, cases)
    }

    /// Fallback: compile match as if-else chain for complex patterns
    fn compile_match_as_if_chain(
        &self,
        scrutinee: &ResolvedExpression<'id>,
        arms: &[crate::semantic::ResolvedMatchArm<'id>],
    ) -> Expr {
        let scrutinee_expr = self.compile_expr(scrutinee);
        let temp_var = Ident::new("__match".into(), DUMMY_SP, SyntaxContext::empty());

        let mut stmts: Vec<Stmt> = vec![
            Stmt::Decl(swc_ecma_ast::Decl::Var(Box::new(swc_ecma_ast::VarDecl {
                span: DUMMY_SP,
                kind: swc_ecma_ast::VarDeclKind::Const,
                declare: false,
                decls: vec![swc_ecma_ast::VarDeclarator {
                    span: DUMMY_SP,
                    name: Pat::Ident(swc_ecma_ast::BindingIdent {
                        id: temp_var.clone(),
                        type_ann: None,
                    }),
                    init: Some(Box::new(scrutinee_expr)),
                    definite: false,
                }],
                ctxt: SyntaxContext::empty(),
            }))),
        ];

        for arm in arms {
            let pattern_condition = self.compile_pattern_condition(&arm.pattern, &temp_var);
            let mut body_stmts: Vec<Stmt> = vec![];

            if self.pattern_has_bindings(&arm.pattern) {
                if let crate::semantic::ResolvedPattern::Slice { front, middle: _, back } = &arm.pattern {
                    if !back.is_empty() {
                        self.compile_slice_pattern_bindings(&mut body_stmts, front, back, &temp_var);
                    } else {
                        let pattern = self.compile_pattern(&arm.pattern);
                        body_stmts.push(Stmt::Decl(swc_ecma_ast::Decl::Var(Box::new(
                            swc_ecma_ast::VarDecl {
                                span: DUMMY_SP,
                                kind: swc_ecma_ast::VarDeclKind::Const,
                                declare: false,
                                decls: vec![swc_ecma_ast::VarDeclarator {
                                    span: DUMMY_SP,
                                    name: pattern,
                                    init: Some(Box::new(Expr::Ident(temp_var.clone()))),
                                    definite: false,
                                }],
                                ctxt: SyntaxContext::empty(),
                            },
                        ))));
                    }
                } else {
                    let pattern = self.compile_pattern(&arm.pattern);
                    body_stmts.push(Stmt::Decl(swc_ecma_ast::Decl::Var(Box::new(
                        swc_ecma_ast::VarDecl {
                            span: DUMMY_SP,
                            kind: swc_ecma_ast::VarDeclKind::Const,
                            declare: false,
                            decls: vec![swc_ecma_ast::VarDeclarator {
                                span: DUMMY_SP,
                                name: pattern,
                                init: Some(Box::new(Expr::Ident(temp_var.clone()))),
                                definite: false,
                            }],
                            ctxt: SyntaxContext::empty(),
                        },
                    ))));
                }
            }

            let body_expr = self.compile_expr(&arm.body);

            if let Some(guard) = &arm.guard {
                let guard_expr = self.compile_expr(guard);
                body_stmts.push(Stmt::If(swc_ecma_ast::IfStmt {
                    span: DUMMY_SP,
                    test: Box::new(guard_expr),
                    cons: Box::new(Stmt::Block(BlockStmt {
                        span: DUMMY_SP,
                        stmts: vec![Stmt::Return(ReturnStmt {
                            span: DUMMY_SP,
                            arg: Some(Box::new(body_expr)),
                        })],
                        ctxt: SyntaxContext::empty(),
                    })),
                    alt: None,
                }));
            } else {
                body_stmts.push(Stmt::Return(ReturnStmt {
                    span: DUMMY_SP,
                    arg: Some(Box::new(body_expr)),
                }));
            }

            if let Some(condition) = pattern_condition {
                stmts.push(Stmt::If(swc_ecma_ast::IfStmt {
                    span: DUMMY_SP,
                    test: Box::new(condition),
                    cons: Box::new(Stmt::Block(BlockStmt {
                        span: DUMMY_SP,
                        stmts: body_stmts,
                        ctxt: SyntaxContext::empty(),
                    })),
                    alt: None,
                }));
            } else {
                // No condition means the pattern always matches (wildcard/fallthrough)
                // Add statements directly without wrapping in unnecessary block
                stmts.extend(body_stmts);
                break;
            }
        }

        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                span: DUMMY_SP,
                expr: Box::new(Expr::Arrow(ArrowExpr {
                    span: DUMMY_SP,
                    params: vec![],
                    body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                        span: DUMMY_SP,
                        stmts,
                        ctxt: SyntaxContext::empty(),
                    })),
                    is_async: false,
                    is_generator: false,
                    type_params: None,
                    return_type: None,
                    ctxt: SyntaxContext::empty(),
                })),
            }))),
            args: vec![],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    /// Compile the body of a switch case for a variant with potentially multiple arms
    fn compile_variant_case_body(
        &self,
        arms: &[&crate::semantic::ResolvedMatchArm<'id>],
        temp_var: &Ident,
    ) -> Vec<Stmt> {
        let mut stmts: Vec<Stmt> = vec![];

        // Add destructuring if any arm has bindings
        let first_arm_with_bindings = arms.iter().find(|arm| self.pattern_has_bindings(&arm.pattern));
        if let Some(arm) = first_arm_with_bindings {
            let pattern = self.compile_pattern(&arm.pattern);
            stmts.push(Stmt::Decl(swc_ecma_ast::Decl::Var(Box::new(
                swc_ecma_ast::VarDecl {
                    span: DUMMY_SP,
                    kind: swc_ecma_ast::VarDeclKind::Const,
                    declare: false,
                    decls: vec![swc_ecma_ast::VarDeclarator {
                        span: DUMMY_SP,
                        name: pattern,
                        init: Some(Box::new(Expr::Ident(temp_var.clone()))),
                        definite: false,
                    }],
                    ctxt: SyntaxContext::empty(),
                },
            ))));
        }

        // Process each arm - arms with guards become if statements
        for (i, arm) in arms.iter().enumerate() {
            let body_expr = self.compile_expr(&arm.body);
            let is_last = i == arms.len() - 1;

            if let Some(guard) = &arm.guard {
                let guard_expr = self.compile_expr(guard);
                stmts.push(Stmt::If(swc_ecma_ast::IfStmt {
                    span: DUMMY_SP,
                    test: Box::new(guard_expr),
                    cons: Box::new(Stmt::Block(BlockStmt {
                        span: DUMMY_SP,
                        stmts: vec![Stmt::Return(ReturnStmt {
                            span: DUMMY_SP,
                            arg: Some(Box::new(body_expr)),
                        })],
                        ctxt: SyntaxContext::empty(),
                    })),
                    alt: None,
                }));
            } else if is_last {
                // Last arm without guard - direct return
                stmts.push(Stmt::Return(ReturnStmt {
                    span: DUMMY_SP,
                    arg: Some(Box::new(body_expr)),
                }));
            } else {
                // Non-last arm without guard - should not happen in well-formed match
                stmts.push(Stmt::Return(ReturnStmt {
                    span: DUMMY_SP,
                    arg: Some(Box::new(body_expr)),
                }));
            }
        }

        stmts
    }

    /// Create a SwitchCase with statements wrapped in a block.
    /// This is required by JavaScript/TypeScript when case bodies contain variable declarations.
    fn make_switch_case(&self, test: Option<Box<Expr>>, stmts: Vec<Stmt>) -> swc_ecma_ast::SwitchCase {
        swc_ecma_ast::SwitchCase {
            span: DUMMY_SP,
            test,
            cons: vec![Stmt::Block(BlockStmt {
                span: DUMMY_SP,
                stmts,
                ctxt: SyntaxContext::empty(),
            })],
        }
    }

    /// Wrap switch in IIFE: (() => { switch(expr) { ... } })()
    fn wrap_switch_in_iife(&self, discriminant: Expr, cases: Vec<swc_ecma_ast::SwitchCase>) -> Expr {
        let switch_stmt = Stmt::Switch(swc_ecma_ast::SwitchStmt {
            span: DUMMY_SP,
            discriminant: Box::new(discriminant),
            cases,
        });

        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                span: DUMMY_SP,
                expr: Box::new(Expr::Arrow(ArrowExpr {
                    span: DUMMY_SP,
                    params: vec![],
                    body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                        span: DUMMY_SP,
                        stmts: vec![switch_stmt],
                        ctxt: SyntaxContext::empty(),
                    })),
                    is_async: false,
                    is_generator: false,
                    type_params: None,
                    return_type: None,
                    ctxt: SyntaxContext::empty(),
                })),
            }))),
            args: vec![],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    /// Wrap switch in IIFE with temp variable binding:
    /// (() => { const __match = expr; switch(__match.prop) { ... } })()
    fn wrap_switch_in_iife_with_binding(
        &self,
        scrutinee: Expr,
        temp_var: Ident,
        discriminant: Expr,
        cases: Vec<swc_ecma_ast::SwitchCase>,
    ) -> Expr {
        let var_decl = Stmt::Decl(swc_ecma_ast::Decl::Var(Box::new(swc_ecma_ast::VarDecl {
            span: DUMMY_SP,
            kind: swc_ecma_ast::VarDeclKind::Const,
            declare: false,
            decls: vec![swc_ecma_ast::VarDeclarator {
                span: DUMMY_SP,
                name: Pat::Ident(swc_ecma_ast::BindingIdent {
                    id: temp_var,
                    type_ann: None,
                }),
                init: Some(Box::new(scrutinee)),
                definite: false,
            }],
            ctxt: SyntaxContext::empty(),
        })));

        let switch_stmt = Stmt::Switch(swc_ecma_ast::SwitchStmt {
            span: DUMMY_SP,
            discriminant: Box::new(discriminant),
            cases,
        });

        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                span: DUMMY_SP,
                expr: Box::new(Expr::Arrow(ArrowExpr {
                    span: DUMMY_SP,
                    params: vec![],
                    body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                        span: DUMMY_SP,
                        stmts: vec![var_decl, switch_stmt],
                        ctxt: SyntaxContext::empty(),
                    })),
                    is_async: false,
                    is_generator: false,
                    type_params: None,
                    return_type: None,
                    ctxt: SyntaxContext::empty(),
                })),
            }))),
            args: vec![],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    /// Generate a condition expression for a pattern match
    /// Returns None for patterns that always match (wildcards, catch-all identifiers)
    fn compile_pattern_condition(
        &self,
        pattern: &crate::semantic::ResolvedPattern<'id>,
        scrutinee: &Ident,
    ) -> Option<Expr> {
        use crate::semantic::ResolvedPattern;
        match pattern {
            ResolvedPattern::Wildcard => None, // Always matches
            ResolvedPattern::Identifier { .. } => None, // Always matches (binds to value)
            ResolvedPattern::Literal(lit) => {
                // Compare scrutinee === literal
                let lit_expr = self.compile_literal(lit);
                Some(Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::EqEqEq,
                    left: Box::new(Expr::Ident(scrutinee.clone())),
                    right: Box::new(lit_expr),
                }))
            }
            ResolvedPattern::Slice { front, middle, back } => {
                // Generate length condition for slice patterns
                let front_len = front.len();
                let back_len = back.len();
                let min_len = front_len + back_len;

                if middle.is_some() || (front_len > 0 && back_len > 0) {
                    // [first, rest @ ..] or [first, .., last] - min length check
                    Some(Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::GtEq,
                        left: Box::new(Expr::Member(MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(Expr::Ident(scrutinee.clone())),
                            prop: MemberProp::Ident(IdentName::new("length".into(), DUMMY_SP)),
                        })),
                        right: Box::new(Expr::Lit(Lit::Num(swc_ecma_ast::Number {
                            span: DUMMY_SP,
                            value: min_len as f64,
                            raw: None,
                        }))),
                    }))
                } else if front_len > 0 {
                    // [a, b, c] - exact length check
                    Some(Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::EqEqEq,
                        left: Box::new(Expr::Member(MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(Expr::Ident(scrutinee.clone())),
                            prop: MemberProp::Ident(IdentName::new("length".into(), DUMMY_SP)),
                        })),
                        right: Box::new(Expr::Lit(Lit::Num(swc_ecma_ast::Number {
                            span: DUMMY_SP,
                            value: front_len as f64,
                            raw: None,
                        }))),
                    }))
                } else {
                    // [] - empty array check
                    Some(Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::EqEqEq,
                        left: Box::new(Expr::Member(MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(Expr::Ident(scrutinee.clone())),
                            prop: MemberProp::Ident(IdentName::new("length".into(), DUMMY_SP)),
                        })),
                        right: Box::new(Expr::Lit(Lit::Num(swc_ecma_ast::Number {
                            span: DUMMY_SP,
                            value: 0.0,
                            raw: None,
                        }))),
                    }))
                }
            }
            ResolvedPattern::Tuple(patterns) => {
                // Tuple with specific length
                let len = patterns.len();
                Some(Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::EqEqEq,
                    left: Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(scrutinee.clone())),
                        prop: MemberProp::Ident(IdentName::new("length".into(), DUMMY_SP)),
                    })),
                    right: Box::new(Expr::Lit(Lit::Num(swc_ecma_ast::Number {
                        span: DUMMY_SP,
                        value: len as f64,
                        raw: None,
                    }))),
                }))
            }
            ResolvedPattern::Or(patterns) => {
                // Any of the patterns matches
                let conditions: Vec<_> = patterns
                    .iter()
                    .filter_map(|p| self.compile_pattern_condition(p, scrutinee))
                    .collect();
                if conditions.is_empty() {
                    None
                } else {
                    Some(conditions.into_iter().reduce(|acc, cond| {
                        Expr::Bin(BinExpr {
                            span: DUMMY_SP,
                            op: BinaryOp::LogicalOr,
                            left: Box::new(acc),
                            right: Box::new(cond),
                        })
                    }).unwrap())
                }
            }
            ResolvedPattern::Range { start, end, inclusive } => {
                // scrutinee >= start && scrutinee <= end (or < for exclusive)
                let start_expr = self.compile_expr(start);
                let end_expr = self.compile_expr(end);
                let end_op = if *inclusive {
                    BinaryOp::LtEq
                } else {
                    BinaryOp::Lt
                };
                Some(Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::LogicalAnd,
                    left: Box::new(Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::GtEq,
                        left: Box::new(Expr::Ident(scrutinee.clone())),
                        right: Box::new(start_expr),
                    })),
                    right: Box::new(Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: end_op,
                        left: Box::new(Expr::Ident(scrutinee.clone())),
                        right: Box::new(end_expr),
                    })),
                }))
            }
            ResolvedPattern::EnumVariant {
                enum_name,
                variant_name,
                variant_pattern: _,
            } => {
                // Handle Option and Result specially since they have different representations
                match (enum_name.as_str(), variant_name.as_str()) {
                    // Option<T> is represented as T | null
                    ("Option", "Some") => {
                        // __match !== null
                        Some(Expr::Bin(BinExpr {
                            span: DUMMY_SP,
                            op: BinaryOp::NotEqEq,
                            left: Box::new(Expr::Ident(scrutinee.clone())),
                            right: Box::new(Expr::Lit(Lit::Null(swc_ecma_ast::Null {
                                span: DUMMY_SP,
                            }))),
                        }))
                    }
                    ("Option", "None") => {
                        // __match === null
                        Some(Expr::Bin(BinExpr {
                            span: DUMMY_SP,
                            op: BinaryOp::EqEqEq,
                            left: Box::new(Expr::Ident(scrutinee.clone())),
                            right: Box::new(Expr::Lit(Lit::Null(swc_ecma_ast::Null {
                                span: DUMMY_SP,
                            }))),
                        }))
                    }
                    // Result<T, E> is represented as { ok: true, value: T } | { ok: false, error: E }
                    ("Result", "Ok") => {
                        // __match.ok === true
                        Some(Expr::Bin(BinExpr {
                            span: DUMMY_SP,
                            op: BinaryOp::EqEqEq,
                            left: Box::new(Expr::Member(MemberExpr {
                                span: DUMMY_SP,
                                obj: Box::new(Expr::Ident(scrutinee.clone())),
                                prop: MemberProp::Ident(IdentName::new("ok".into(), DUMMY_SP)),
                            })),
                            right: Box::new(Expr::Lit(Lit::Bool(swc_ecma_ast::Bool {
                                span: DUMMY_SP,
                                value: true,
                            }))),
                        }))
                    }
                    ("Result", "Err") => {
                        // __match.ok === false
                        Some(Expr::Bin(BinExpr {
                            span: DUMMY_SP,
                            op: BinaryOp::EqEqEq,
                            left: Box::new(Expr::Member(MemberExpr {
                                span: DUMMY_SP,
                                obj: Box::new(Expr::Ident(scrutinee.clone())),
                                prop: MemberProp::Ident(IdentName::new("ok".into(), DUMMY_SP)),
                            })),
                            right: Box::new(Expr::Lit(Lit::Bool(swc_ecma_ast::Bool {
                                span: DUMMY_SP,
                                value: false,
                            }))),
                        }))
                    }
                    // For user-defined enums, check if it's a simple enum (all unit variants)
                    // Simple enums: __match === "VariantName"
                    // Complex enums: __match.tag === "VariantName"
                    _ => {
                        // Try to determine if this is a simple enum
                        let is_simple_enum = self.is_simple_enum(enum_name);

                        if is_simple_enum {
                            // Simple enum - direct comparison
                            Some(Expr::Bin(BinExpr {
                                span: DUMMY_SP,
                                op: BinaryOp::EqEqEq,
                                left: Box::new(Expr::Ident(scrutinee.clone())),
                                right: Box::new(Expr::Lit(Lit::Str(Str {
                                    span: DUMMY_SP,
                                    value: variant_name.clone().into(),
                                    raw: None,
                                }))),
                            }))
                        } else {
                            // Complex enum - check .tag property
                            Some(Expr::Bin(BinExpr {
                                span: DUMMY_SP,
                                op: BinaryOp::EqEqEq,
                                left: Box::new(Expr::Member(MemberExpr {
                                    span: DUMMY_SP,
                                    obj: Box::new(Expr::Ident(scrutinee.clone())),
                                    prop: MemberProp::Ident(IdentName::new("tag".into(), DUMMY_SP)),
                                })),
                                right: Box::new(Expr::Lit(Lit::Str(Str {
                                    span: DUMMY_SP,
                                    value: variant_name.clone().into(),
                                    raw: None,
                                }))),
                            }))
                        }
                    }
                }
            }
            _ => None, // Struct patterns and others - treat as always matching for now
        }
    }

    /// Generate bindings for slice patterns like [first, .., last]
    /// where we can't use normal destructuring
    fn compile_slice_pattern_bindings(
        &self,
        stmts: &mut Vec<Stmt>,
        front: &[crate::semantic::ResolvedPattern<'id>],
        back: &[crate::semantic::ResolvedPattern<'id>],
        scrutinee: &Ident,
    ) {
        // For [first, second, .., second_last, last]:
        // const first = __match[0];
        // const second = __match[1];
        // const second_last = __match[__match.length - 2];
        // const last = __match[__match.length - 1];

        // Generate front element bindings
        for (i, pattern) in front.iter().enumerate() {
            if self.pattern_has_bindings(pattern) {
                let name = self.compile_pattern(pattern);
                let index_expr = Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(Expr::Ident(scrutinee.clone())),
                    prop: MemberProp::Computed(ComputedPropName {
                        span: DUMMY_SP,
                        expr: Box::new(Expr::Lit(Lit::Num(swc_ecma_ast::Number {
                            span: DUMMY_SP,
                            value: i as f64,
                            raw: None,
                        }))),
                    }),
                });
                stmts.push(Stmt::Decl(swc_ecma_ast::Decl::Var(Box::new(
                    swc_ecma_ast::VarDecl {
                        span: DUMMY_SP,
                        kind: swc_ecma_ast::VarDeclKind::Const,
                        declare: false,
                        decls: vec![swc_ecma_ast::VarDeclarator {
                            span: DUMMY_SP,
                            name,
                            init: Some(Box::new(index_expr)),
                            definite: false,
                        }],
                        ctxt: SyntaxContext::empty(),
                    },
                ))));
            }
        }

        // Generate back element bindings (from the end)
        let back_len = back.len();
        for (i, pattern) in back.iter().enumerate() {
            if self.pattern_has_bindings(pattern) {
                let name = self.compile_pattern(pattern);
                let offset = back_len - i;
                // __match[__match.length - offset]
                let index_expr = Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(Expr::Ident(scrutinee.clone())),
                    prop: MemberProp::Computed(ComputedPropName {
                        span: DUMMY_SP,
                        expr: Box::new(Expr::Bin(BinExpr {
                            span: DUMMY_SP,
                            op: BinaryOp::Sub,
                            left: Box::new(Expr::Member(MemberExpr {
                                span: DUMMY_SP,
                                obj: Box::new(Expr::Ident(scrutinee.clone())),
                                prop: MemberProp::Ident(IdentName::new("length".into(), DUMMY_SP)),
                            })),
                            right: Box::new(Expr::Lit(Lit::Num(swc_ecma_ast::Number {
                                span: DUMMY_SP,
                                value: offset as f64,
                                raw: None,
                            }))),
                        })),
                    }),
                });
                stmts.push(Stmt::Decl(swc_ecma_ast::Decl::Var(Box::new(
                    swc_ecma_ast::VarDecl {
                        span: DUMMY_SP,
                        kind: swc_ecma_ast::VarDeclKind::Const,
                        declare: false,
                        decls: vec![swc_ecma_ast::VarDeclarator {
                            span: DUMMY_SP,
                            name,
                            init: Some(Box::new(index_expr)),
                            definite: false,
                        }],
                        ctxt: SyntaxContext::empty(),
                    },
                ))));
            }
        }
    }

    /// Check if a pattern has any variable bindings that need to be extracted
    fn pattern_has_bindings(&self, pattern: &crate::semantic::ResolvedPattern<'id>) -> bool {
        use crate::semantic::{EnumVariantPattern, ResolvedPattern};
        match pattern {
            ResolvedPattern::Identifier { .. } => true,
            ResolvedPattern::Tuple(patterns) => {
                patterns.iter().any(|p| self.pattern_has_bindings(p))
            }
            ResolvedPattern::Struct { fields, .. } => {
                fields.iter().any(|(_, p)| self.pattern_has_bindings(p))
            }
            ResolvedPattern::Wildcard => false,
            ResolvedPattern::Literal(_) => false,
            ResolvedPattern::Or(patterns) => patterns.iter().any(|p| self.pattern_has_bindings(p)),
            ResolvedPattern::At { .. } => true,
            ResolvedPattern::Range { .. } => false,
            ResolvedPattern::Slice { front, middle, back } => {
                front.iter().any(|p| self.pattern_has_bindings(p))
                    || middle.is_some() // middle is a SymbolId, so any value means a binding exists
                    || back.iter().any(|p| self.pattern_has_bindings(p))
            }
            ResolvedPattern::EnumVariant { variant_pattern, .. } => match variant_pattern {
                EnumVariantPattern::Unit => false,
                EnumVariantPattern::Tuple(patterns) => {
                    patterns.iter().any(|p| self.pattern_has_bindings(p))
                }
                EnumVariantPattern::Struct(fields) => {
                    fields.iter().any(|(_, p)| self.pattern_has_bindings(p))
                }
            },
        }
    }

    fn compile_block_expr(&self, block: &crate::semantic::ResolvedBlock<'id>) -> Expr {
        // If block has only a tail expression, return it directly
        if block.statements.is_empty()
            && let Some(tail) = &block.tail_expression {
                return self.compile_expr(tail);
            }

        // Otherwise, create an IIFE
        let stmts = self.compile_block_stmts(block);
        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                span: DUMMY_SP,
                expr: Box::new(Expr::Arrow(ArrowExpr {
                    span: DUMMY_SP,
                    params: vec![],
                    body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                        span: DUMMY_SP,
                        stmts,
                        ctxt: SyntaxContext::empty(),
                    })),
                    is_async: false,
                    is_generator: false,
                    type_params: None,
                    return_type: None,
                    ctxt: SyntaxContext::empty(),
                })),
            }))),
            args: vec![],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    fn compile_struct_literal(
        &self,
        _struct_id: crate::semantic::SymbolId,
        fields: &[(String, ResolvedExpression<'id>)],
    ) -> Expr {
        let props: Vec<PropOrSpread> = fields
            .iter()
            .map(|(name, value)| {
                PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                    swc_ecma_ast::KeyValueProp {
                        key: swc_ecma_ast::PropName::Ident(IdentName::new(
                            name.to_case(Case::Camel).into(),
                            DUMMY_SP,
                        )),
                        value: Box::new(self.compile_expr(value)),
                    },
                )))
            })
            .collect();

        Expr::Object(ObjectLit {
            span: DUMMY_SP,
            props,
        })
    }

    fn compile_tuple_literal(&self, elements: &[ResolvedExpression<'id>]) -> Expr {
        let elems: Vec<Option<ExprOrSpread>> = elements
            .iter()
            .map(|e| {
                Some(ExprOrSpread {
                    spread: None,
                    expr: Box::new(self.compile_expr(e)),
                })
            })
            .collect();

        Expr::Array(ArrayLit {
            span: DUMMY_SP,
            elems,
        })
    }

    fn compile_array_literal(&self, elements: &[ResolvedExpression<'id>]) -> Expr {
        let elems: Vec<Option<ExprOrSpread>> = elements
            .iter()
            .map(|e| {
                Some(ExprOrSpread {
                    spread: None,
                    expr: Box::new(self.compile_expr(e)),
                })
            })
            .collect();

        Expr::Array(ArrayLit {
            span: DUMMY_SP,
            elems,
        })
    }

    fn compile_closure(
        &self,
        params: &[crate::semantic::ResolvedPattern<'id>],
        body: &ResolvedExpression<'id>,
    ) -> Expr {
        use crate::codegen::types::TypeCompiler;

        // Compile each parameter pattern into a Pat with type annotations
        let type_compiler = TypeCompiler::new();
        let compiled_params: Vec<Pat> = params
            .iter()
            .map(|p| self.compile_pattern_with_type(p, &type_compiler))
            .collect();

        Expr::Arrow(ArrowExpr {
            span: DUMMY_SP,
            params: compiled_params,
            body: Box::new(BlockStmtOrExpr::Expr(Box::new(self.compile_expr(body)))),
            is_async: false,
            is_generator: false,
            type_params: None,
            return_type: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    /// Compile a pattern with type annotation for closure parameters
    fn compile_pattern_with_type(
        &self,
        pattern: &crate::semantic::ResolvedPattern<'id>,
        type_compiler: &crate::codegen::types::TypeCompiler,
    ) -> Pat {
        use crate::semantic::{ResolvedPattern, ResolvedType, SymbolInfo};

        match pattern {
            ResolvedPattern::Identifier { name, id, .. } => {
                // Look up the type from the symbol table
                let type_ann = if let Some(SymbolInfo::Variable { ty, .. }) =
                    self.module.symbol_table.get(*id)
                {
                    // Only add type annotation if we have a concrete type (not Unknown)
                    if !matches!(ty, ResolvedType::Unknown) {
                        let ts_type = type_compiler.compile(ty);
                        Some(Box::new(swc_ecma_ast::TsTypeAnn {
                            span: DUMMY_SP,
                            type_ann: Box::new(ts_type),
                        }))
                    } else {
                        None
                    }
                } else {
                    None
                };

                Pat::Ident(swc_ecma_ast::BindingIdent {
                    id: Ident::new(
                        name.to_case(Case::Camel).into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ),
                    type_ann,
                })
            }
            ResolvedPattern::Tuple(patterns) => {
                let elems: Vec<Option<Pat>> = patterns
                    .iter()
                    .map(|p| Some(self.compile_pattern_with_type(p, type_compiler)))
                    .collect();
                Pat::Array(swc_ecma_ast::ArrayPat {
                    span: DUMMY_SP,
                    elems,
                    optional: false,
                    type_ann: None,
                })
            }
            ResolvedPattern::Wildcard => {
                let unique_name = self.unique_wildcard();
                Pat::Ident(swc_ecma_ast::BindingIdent {
                    id: Ident::new(unique_name.into(), DUMMY_SP, SyntaxContext::empty()),
                    type_ann: None,
                })
            }
            // For other patterns, fall back to regular pattern compilation
            _ => self.compile_pattern(pattern),
        }
    }

    fn compile_loop_expr(&self, block: &crate::semantic::ResolvedBlock<'id>) -> Expr {
        // while (true) { ... }
        let stmts = self.compile_block_stmts(block);
        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                span: DUMMY_SP,
                expr: Box::new(Expr::Arrow(ArrowExpr {
                    span: DUMMY_SP,
                    params: vec![],
                    body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                        span: DUMMY_SP,
                        stmts: vec![Stmt::While(swc_ecma_ast::WhileStmt {
                            span: DUMMY_SP,
                            test: Box::new(Expr::Lit(Lit::Bool(swc_ecma_ast::Bool {
                                span: DUMMY_SP,
                                value: true,
                            }))),
                            body: Box::new(Stmt::Block(BlockStmt {
                                span: DUMMY_SP,
                                stmts,
                                ctxt: SyntaxContext::empty(),
                            })),
                        })],
                        ctxt: SyntaxContext::empty(),
                    })),
                    is_async: false,
                    is_generator: false,
                    type_params: None,
                    return_type: None,
                    ctxt: SyntaxContext::empty(),
                })),
            }))),
            args: vec![],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    fn compile_while_expr(
        &self,
        condition: &ResolvedExpression<'id>,
        block: &crate::semantic::ResolvedBlock<'id>,
    ) -> Expr {
        let cond = self.compile_expr(condition);
        let stmts = self.compile_block_stmts(block);
        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                span: DUMMY_SP,
                expr: Box::new(Expr::Arrow(ArrowExpr {
                    span: DUMMY_SP,
                    params: vec![],
                    body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                        span: DUMMY_SP,
                        stmts: vec![Stmt::While(swc_ecma_ast::WhileStmt {
                            span: DUMMY_SP,
                            test: Box::new(cond),
                            body: Box::new(Stmt::Block(BlockStmt {
                                span: DUMMY_SP,
                                stmts,
                                ctxt: SyntaxContext::empty(),
                            })),
                        })],
                        ctxt: SyntaxContext::empty(),
                    })),
                    is_async: false,
                    is_generator: false,
                    type_params: None,
                    return_type: None,
                    ctxt: SyntaxContext::empty(),
                })),
            }))),
            args: vec![],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    fn compile_for_expr(
        &self,
        pattern: &crate::semantic::ResolvedPattern<'id>,
        iterator: &ResolvedExpression<'id>,
        block: &crate::semantic::ResolvedBlock<'id>,
    ) -> Expr {
        let iter_expr = self.compile_expr(iterator);
        let stmts = self.compile_block_stmts(block);
        // Compile the pattern for the loop variable
        let loop_var_pat = self.compile_pattern(pattern);

        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                span: DUMMY_SP,
                expr: Box::new(Expr::Arrow(ArrowExpr {
                    span: DUMMY_SP,
                    params: vec![],
                    body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                        span: DUMMY_SP,
                        stmts: vec![Stmt::ForOf(swc_ecma_ast::ForOfStmt {
                            span: DUMMY_SP,
                            is_await: false,
                            left: swc_ecma_ast::ForHead::VarDecl(Box::new(
                                swc_ecma_ast::VarDecl {
                                    span: DUMMY_SP,
                                    kind: swc_ecma_ast::VarDeclKind::Const,
                                    declare: false,
                                    decls: vec![swc_ecma_ast::VarDeclarator {
                                        span: DUMMY_SP,
                                        name: loop_var_pat,
                                        init: None,
                                        definite: false,
                                    }],
                                    ctxt: SyntaxContext::empty(),
                                },
                            )),
                            right: Box::new(iter_expr),
                            body: Box::new(Stmt::Block(BlockStmt {
                                span: DUMMY_SP,
                                stmts,
                                ctxt: SyntaxContext::empty(),
                            })),
                        })],
                        ctxt: SyntaxContext::empty(),
                    })),
                    is_async: false,
                    is_generator: false,
                    type_params: None,
                    return_type: None,
                    ctxt: SyntaxContext::empty(),
                })),
            }))),
            args: vec![],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    fn undefined_expr(&self) -> Expr {
        Expr::Ident(Ident::new(
            "undefined".into(),
            DUMMY_SP,
            SyntaxContext::empty(),
        ))
    }

    fn compile_macro_call(
        &self,
        name: &str,
        format_string: Option<&str>,
        args: &[ResolvedExpression<'id>],
    ) -> Expr {
        match name {
            // format!("template {}", arg) -> template literal or string concat
            "format" => self.compile_format_macro(format_string, args),

            // vec![a, b, c] -> [a, b, c]
            "vec" => {
                let elems: Vec<Option<ExprOrSpread>> = args
                    .iter()
                    .map(|e| {
                        Some(ExprOrSpread {
                            spread: None,
                            expr: Box::new(self.compile_expr(e)),
                        })
                    })
                    .collect();
                Expr::Array(ArrayLit {
                    span: DUMMY_SP,
                    elems,
                })
            }

            // println!("template {}", arg) -> console.log(template)
            "println" | "print" => {
                let log_arg = if let Some(fmt) = format_string {
                    self.compile_format_string(fmt, args)
                } else if let Some(first) = args.first() {
                    self.compile_expr(first)
                } else {
                    Expr::Lit(Lit::Str(Str {
                        span: DUMMY_SP,
                        value: "".into(),
                        raw: None,
                    }))
                };
                self.console_call("log", log_arg)
            }

            // eprintln!("template {}", arg) -> console.error(template)
            "eprintln" | "eprint" => {
                let log_arg = if let Some(fmt) = format_string {
                    self.compile_format_string(fmt, args)
                } else if let Some(first) = args.first() {
                    self.compile_expr(first)
                } else {
                    Expr::Lit(Lit::Str(Str {
                        span: DUMMY_SP,
                        value: "".into(),
                        raw: None,
                    }))
                };
                self.console_call("error", log_arg)
            }

            // panic!("message") -> throw new Error("message")
            "panic" => {
                let msg = if let Some(fmt) = format_string {
                    self.compile_format_string(fmt, args)
                } else {
                    Expr::Lit(Lit::Str(Str {
                        span: DUMMY_SP,
                        value: "panic!".into(),
                        raw: None,
                    }))
                };
                self.throw_error(msg)
            }

            // unreachable!() -> throw new Error("unreachable")
            "unreachable" => {
                let msg = if let Some(fmt) = format_string {
                    self.compile_format_string(fmt, args)
                } else {
                    Expr::Lit(Lit::Str(Str {
                        span: DUMMY_SP,
                        value: "unreachable code reached".into(),
                        raw: None,
                    }))
                };
                self.throw_error(msg)
            }

            // todo!() -> throw new Error("not yet implemented")
            "todo" => {
                let msg = if let Some(fmt) = format_string {
                    self.compile_format_string(fmt, args)
                } else {
                    Expr::Lit(Lit::Str(Str {
                        span: DUMMY_SP,
                        value: "not yet implemented".into(),
                        raw: None,
                    }))
                };
                self.throw_error(msg)
            }

            // unimplemented!() -> throw new Error("not implemented")
            "unimplemented" => {
                let msg = if let Some(fmt) = format_string {
                    self.compile_format_string(fmt, args)
                } else {
                    Expr::Lit(Lit::Str(Str {
                        span: DUMMY_SP,
                        value: "not implemented".into(),
                        raw: None,
                    }))
                };
                self.throw_error(msg)
            }

            // assert!(condition) -> if (!condition) throw new Error("assertion failed")
            // assert!(condition, "message") -> if (!condition) throw new Error("message")
            "assert" | "debug_assert" => {
                if let Some(first) = args.first() {
                    let condition = self.compile_expr(first);
                    let msg = if let Some(fmt) = format_string {
                        // format string is the second argument
                        self.compile_format_string(fmt, &args[1..])
                    } else {
                        Expr::Lit(Lit::Str(Str {
                            span: DUMMY_SP,
                            value: "assertion failed".into(),
                            raw: None,
                        }))
                    };
                    self.compile_assert(condition, msg)
                } else {
                    self.undefined_expr()
                }
            }

            // assert_eq!(a, b) -> if (a !== b) throw new Error("assertion failed: a != b")
            "assert_eq" | "debug_assert_eq" => {
                if args.len() >= 2 {
                    let left = self.compile_expr(&args[0]);
                    let right = self.compile_expr(&args[1]);
                    let condition = Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::EqEqEq,
                        left: Box::new(left),
                        right: Box::new(right),
                    });
                    let msg = Expr::Lit(Lit::Str(Str {
                        span: DUMMY_SP,
                        value: "assertion failed: values are not equal".into(),
                        raw: None,
                    }));
                    self.compile_assert(condition, msg)
                } else {
                    self.undefined_expr()
                }
            }

            // assert_ne!(a, b) -> if (a === b) throw new Error("assertion failed: a == b")
            "assert_ne" | "debug_assert_ne" => {
                if args.len() >= 2 {
                    let left = self.compile_expr(&args[0]);
                    let right = self.compile_expr(&args[1]);
                    let condition = Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::NotEqEq,
                        left: Box::new(left),
                        right: Box::new(right),
                    });
                    let msg = Expr::Lit(Lit::Str(Str {
                        span: DUMMY_SP,
                        value: "assertion failed: values are equal".into(),
                        raw: None,
                    }));
                    self.compile_assert(condition, msg)
                } else {
                    self.undefined_expr()
                }
            }

            // dbg!(expr) -> (console.log(expr), expr)[1] or just expr with side-effect
            "dbg" => {
                if let Some(first) = args.first() {
                    let expr = self.compile_expr(first);
                    // Create: (console.log("expr =", expr), expr)
                    // We'll just return the expression and log it
                    let log_call = Expr::Call(CallExpr {
                        span: DUMMY_SP,
                        callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(Expr::Ident(Ident::new(
                                "console".into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ))),
                            prop: MemberProp::Ident(IdentName::new("log".into(), DUMMY_SP)),
                        }))),
                        args: vec![ExprOrSpread {
                            spread: None,
                            expr: Box::new(expr.clone()),
                        }],
                        type_args: None,
                        ctxt: SyntaxContext::empty(),
                    });
                    // Use comma expression to log and return: (console.log(x), x)
                    Expr::Paren(ParenExpr {
                        span: DUMMY_SP,
                        expr: Box::new(Expr::Seq(swc_ecma_ast::SeqExpr {
                            span: DUMMY_SP,
                            exprs: vec![Box::new(log_call), Box::new(expr)],
                        })),
                    })
                } else {
                    self.undefined_expr()
                }
            }

            // Unknown macro - return undefined
            _ => self.undefined_expr(),
        }
    }

    /// Compile format!() macro to a template literal
    fn compile_format_macro(
        &self,
        format_string: Option<&str>,
        args: &[ResolvedExpression<'id>],
    ) -> Expr {
        if let Some(fmt) = format_string {
            self.compile_format_string(fmt, args)
        } else {
            // No format string - just concatenate args
            if args.is_empty() {
                Expr::Lit(Lit::Str(Str {
                    span: DUMMY_SP,
                    value: "".into(),
                    raw: None,
                }))
            } else if args.len() == 1 {
                self.compile_expr(&args[0])
            } else {
                // Join with empty string
                let compiled_args: Vec<Expr> = args.iter().map(|a| self.compile_expr(a)).collect();
                compiled_args.into_iter().reduce(|acc, arg| {
                    Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::Add,
                        left: Box::new(acc),
                        right: Box::new(arg),
                    })
                }).unwrap_or_else(|| self.undefined_expr())
            }
        }
    }

    /// Compile a format string with arguments to a template literal
    fn compile_format_string(&self, fmt: &str, args: &[ResolvedExpression<'id>]) -> Expr {
        // Parse format string and build template literal
        // Format: "text {} more {} end" with args [a, b]
        // Result: `text ${a} more ${b} end`

        let mut quasis = Vec::new();
        let mut exprs = Vec::new();
        let mut current_text = String::new();
        let mut chars = fmt.chars().peekable();
        let mut arg_idx = 0;

        while let Some(c) = chars.next() {
            if c == '{' {
                if chars.peek() == Some(&'{') {
                    // Escaped {{ -> {
                    chars.next();
                    current_text.push('{');
                } else {
                    // Start of placeholder
                    // Read until }
                    let mut placeholder = String::new();
                    while let Some(pc) = chars.next() {
                        if pc == '}' {
                            break;
                        }
                        placeholder.push(pc);
                    }

                    // Add the text before this placeholder
                    quasis.push(swc_ecma_ast::TplElement {
                        span: DUMMY_SP,
                        tail: false,
                        cooked: Some(current_text.clone().into()),
                        raw: current_text.clone().into(),
                    });
                    current_text.clear();

                    // Add the expression
                    // Check if placeholder has a name (e.g., {name} or {0})
                    let expr = if placeholder.is_empty() || placeholder.starts_with(':') {
                        // Positional: {} or {:?}
                        if arg_idx < args.len() {
                            let e = self.compile_expr(&args[arg_idx]);
                            arg_idx += 1;
                            e
                        } else {
                            self.undefined_expr()
                        }
                    } else if let Ok(idx) = placeholder.parse::<usize>() {
                        // Numbered: {0}, {1}
                        if idx < args.len() {
                            self.compile_expr(&args[idx])
                        } else {
                            self.undefined_expr()
                        }
                    } else {
                        // Named placeholder - just use as variable name
                        Expr::Ident(Ident::new(
                            placeholder.to_case(Case::Camel).into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))
                    };
                    exprs.push(Box::new(expr));
                }
            } else if c == '}' {
                if chars.peek() == Some(&'}') {
                    // Escaped }} -> }
                    chars.next();
                    current_text.push('}');
                } else {
                    current_text.push(c);
                }
            } else {
                current_text.push(c);
            }
        }

        // Add final text
        quasis.push(swc_ecma_ast::TplElement {
            span: DUMMY_SP,
            tail: true,
            cooked: Some(current_text.clone().into()),
            raw: current_text.into(),
        });

        // If no expressions, just return a string literal
        if exprs.is_empty() {
            let text = quasis.first().map(|q| q.raw.to_string()).unwrap_or_default();
            return Expr::Lit(Lit::Str(Str {
                span: DUMMY_SP,
                value: text.into(),
                raw: None,
            }));
        }

        Expr::Tpl(swc_ecma_ast::Tpl {
            span: DUMMY_SP,
            exprs,
            quasis,
        })
    }

    /// Create a console.xxx(arg) call
    fn console_call(&self, method: &str, arg: Expr) -> Expr {
        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(Expr::Ident(Ident::new(
                    "console".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                prop: MemberProp::Ident(IdentName::new(method.into(), DUMMY_SP)),
            }))),
            args: vec![ExprOrSpread {
                spread: None,
                expr: Box::new(arg),
            }],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    /// Create a throw new Error(msg) expression
    /// Note: In expression context, we wrap in an IIFE
    fn throw_error(&self, msg: Expr) -> Expr {
        // (() => { throw new Error(msg); })()
        let throw_stmt = Stmt::Throw(swc_ecma_ast::ThrowStmt {
            span: DUMMY_SP,
            arg: Box::new(Expr::New(swc_ecma_ast::NewExpr {
                span: DUMMY_SP,
                callee: Box::new(Expr::Ident(Ident::new(
                    "Error".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                args: Some(vec![ExprOrSpread {
                    spread: None,
                    expr: Box::new(msg),
                }]),
                type_args: None,
                ctxt: SyntaxContext::empty(),
            })),
        });

        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                span: DUMMY_SP,
                expr: Box::new(Expr::Arrow(ArrowExpr {
                    span: DUMMY_SP,
                    params: vec![],
                    body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                        span: DUMMY_SP,
                        stmts: vec![throw_stmt],
                        ctxt: SyntaxContext::empty(),
                    })),
                    is_async: false,
                    is_generator: false,
                    type_params: None,
                    return_type: None,
                    ctxt: SyntaxContext::empty(),
                })),
            }))),
            args: vec![],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    /// Compile assert: if (!condition) throw new Error(msg)
    fn compile_assert(&self, condition: Expr, msg: Expr) -> Expr {
        // (() => { if (!condition) throw new Error(msg); })()
        let throw_stmt = Stmt::Throw(swc_ecma_ast::ThrowStmt {
            span: DUMMY_SP,
            arg: Box::new(Expr::New(swc_ecma_ast::NewExpr {
                span: DUMMY_SP,
                callee: Box::new(Expr::Ident(Ident::new(
                    "Error".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                args: Some(vec![ExprOrSpread {
                    spread: None,
                    expr: Box::new(msg),
                }]),
                type_args: None,
                ctxt: SyntaxContext::empty(),
            })),
        });

        let if_stmt = Stmt::If(swc_ecma_ast::IfStmt {
            span: DUMMY_SP,
            test: Box::new(Expr::Unary(UnaryExpr {
                span: DUMMY_SP,
                op: UnaryOp::Bang,
                arg: Box::new(condition),
            })),
            cons: Box::new(throw_stmt),
            alt: None,
        });

        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                span: DUMMY_SP,
                expr: Box::new(Expr::Arrow(ArrowExpr {
                    span: DUMMY_SP,
                    params: vec![],
                    body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                        span: DUMMY_SP,
                        stmts: vec![if_stmt],
                        ctxt: SyntaxContext::empty(),
                    })),
                    is_async: false,
                    is_generator: false,
                    type_params: None,
                    return_type: None,
                    ctxt: SyntaxContext::empty(),
                })),
            }))),
            args: vec![],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    /// Compile tuple struct literal: Cents(100) -> { tag: "Cents", 0: 100 }
    fn compile_tuple_struct_literal(
        &self,
        struct_name: &str,
        fields: &[ResolvedExpression<'id>],
    ) -> Expr {
        let mut props: Vec<PropOrSpread> = vec![
            // Add the discriminant tag
            PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                swc_ecma_ast::KeyValueProp {
                    key: swc_ecma_ast::PropName::Ident(IdentName::new("tag".into(), DUMMY_SP)),
                    value: Box::new(Expr::Lit(Lit::Str(Str {
                        span: DUMMY_SP,
                        value: struct_name.into(),
                        raw: None,
                    }))),
                },
            ))),
        ];

        // Add numbered fields
        for (idx, value) in fields.iter().enumerate() {
            props.push(PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                swc_ecma_ast::KeyValueProp {
                    key: swc_ecma_ast::PropName::Num(Number {
                        span: DUMMY_SP,
                        value: idx as f64,
                        raw: None,
                    }),
                    value: Box::new(self.compile_expr(value)),
                },
            ))));
        }

        Expr::Object(ObjectLit {
            span: DUMMY_SP,
            props,
        })
    }

    /// Compile enum variant literal: Message::Move { x, y } -> { tag: "Move", x, y }
    fn compile_enum_variant_literal(
        &self,
        variant_name: &str,
        variant_kind: &EnumVariantKind<'id>,
    ) -> Expr {
        let mut props: Vec<PropOrSpread> = vec![
            // Add the discriminant tag
            PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                swc_ecma_ast::KeyValueProp {
                    key: swc_ecma_ast::PropName::Ident(IdentName::new("tag".into(), DUMMY_SP)),
                    value: Box::new(Expr::Lit(Lit::Str(Str {
                        span: DUMMY_SP,
                        value: variant_name.into(),
                        raw: None,
                    }))),
                },
            ))),
        ];

        match variant_kind {
            EnumVariantKind::Unit => {
                // Unit variant: just { tag: "Quit" }
            }
            EnumVariantKind::Tuple(fields) => {
                // Tuple variant: { tag: "Move", 0: x, 1: y }
                for (idx, value) in fields.iter().enumerate() {
                    props.push(PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                        swc_ecma_ast::KeyValueProp {
                            key: swc_ecma_ast::PropName::Num(Number {
                                span: DUMMY_SP,
                                value: idx as f64,
                                raw: None,
                            }),
                            value: Box::new(self.compile_expr(value)),
                        },
                    ))));
                }
            }
            EnumVariantKind::Struct(fields) => {
                // Struct variant: { tag: "Move", x: 10, y: 20 }
                for (name, value) in fields {
                    props.push(PropOrSpread::Prop(Box::new(swc_ecma_ast::Prop::KeyValue(
                        swc_ecma_ast::KeyValueProp {
                            key: swc_ecma_ast::PropName::Ident(IdentName::new(
                                name.to_case(Case::Camel).into(),
                                DUMMY_SP,
                            )),
                            value: Box::new(self.compile_expr(value)),
                        },
                    ))));
                }
            }
        }

        Expr::Object(ObjectLit {
            span: DUMMY_SP,
            props,
        })
    }

    /// Compile standard library type constructor
    fn compile_std_type_constructor(
        &self,
        type_name: &str,
        method_name: &str,
        args: &[ResolvedExpression<'id>],
    ) -> Expr {
        match (type_name, method_name) {
            // Vec::new() -> []
            ("Vec", "new") | ("Vec", "default") => Expr::Array(ArrayLit {
                span: DUMMY_SP,
                elems: vec![],
            }),
            // Vec::with_capacity(n) -> []
            ("Vec", "with_capacity") => Expr::Array(ArrayLit {
                span: DUMMY_SP,
                elems: vec![],
            }),
            // String::new() -> ""
            ("String", "new") | ("String", "default") => Expr::Lit(Lit::Str(Str {
                span: DUMMY_SP,
                value: "".into(),
                raw: None,
            })),
            // String::from(s) -> s
            ("String", "from") => {
                if let Some(arg) = args.first() {
                    self.compile_expr(arg)
                } else {
                    Expr::Lit(Lit::Str(Str {
                        span: DUMMY_SP,
                        value: "".into(),
                        raw: None,
                    }))
                }
            }
            // HashMap::new(), BTreeMap::new() -> new Map()
            ("HashMap" | "BTreeMap", "new" | "default") => Expr::New(swc_ecma_ast::NewExpr {
                span: DUMMY_SP,
                callee: Box::new(Expr::Ident(Ident::new(
                    "Map".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                args: Some(vec![]),
                type_args: None,
                ctxt: SyntaxContext::empty(),
            }),
            // HashSet::new(), BTreeSet::new() -> new Set()
            ("HashSet" | "BTreeSet", "new" | "default") => Expr::New(swc_ecma_ast::NewExpr {
                span: DUMMY_SP,
                callee: Box::new(Expr::Ident(Ident::new(
                    "Set".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                args: Some(vec![]),
                type_args: None,
                ctxt: SyntaxContext::empty(),
            }),
            // VecDeque::new() -> []
            ("VecDeque" | "LinkedList" | "BinaryHeap", "new" | "default") => {
                Expr::Array(ArrayLit {
                    span: DUMMY_SP,
                    elems: vec![],
                })
            }
            // VecDeque::from(array) -> [...array] or just array if it's already an array literal
            ("VecDeque" | "LinkedList" | "BinaryHeap" | "Vec", "from") => {
                if let Some(arg) = args.first() {
                    // Just pass through - the array is already an array
                    self.compile_expr(arg)
                } else {
                    Expr::Array(ArrayLit {
                        span: DUMMY_SP,
                        elems: vec![],
                    })
                }
            }
            // Instant::now() -> Date.now()
            ("Instant", "now") => Expr::Call(CallExpr {
                span: DUMMY_SP,
                callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(Expr::Ident(Ident::new(
                        "Date".into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ))),
                    prop: MemberProp::Ident(IdentName::new("now".into(), DUMMY_SP)),
                }))),
                args: vec![],
                type_args: None,
                ctxt: SyntaxContext::empty(),
            }),
            // SystemTime::now() -> new Date()
            ("SystemTime", "now") => Expr::New(swc_ecma_ast::NewExpr {
                span: DUMMY_SP,
                callee: Box::new(Expr::Ident(Ident::new(
                    "Date".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                args: Some(vec![]),
                type_args: None,
                ctxt: SyntaxContext::empty(),
            }),
            // SystemTime::UNIX_EPOCH -> new Date(0)
            ("SystemTime", "UNIX_EPOCH") => Expr::New(swc_ecma_ast::NewExpr {
                span: DUMMY_SP,
                callee: Box::new(Expr::Ident(Ident::new(
                    "Date".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                args: Some(vec![ExprOrSpread {
                    spread: None,
                    expr: Box::new(Expr::Lit(Lit::Num(Number {
                        span: DUMMY_SP,
                        value: 0.0,
                        raw: None,
                    }))),
                }]),
                type_args: None,
                ctxt: SyntaxContext::empty(),
            }),
            // Duration methods
            ("Duration", "as_secs") => {
                // For a duration from date subtraction, convert ms to seconds
                if let Some(arg) = args.first() {
                    Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::Div,
                        left: Box::new(self.compile_expr(arg)),
                        right: Box::new(Expr::Lit(Lit::Num(Number {
                            span: DUMMY_SP,
                            value: 1000.0,
                            raw: None,
                        }))),
                    })
                } else {
                    self.undefined_expr()
                }
            }
            // PhantomData - just return undefined (it's a zero-sized type marker)
            ("PhantomData", _) => self.undefined_expr(),
            // Box::new(value), Rc::new(value), Arc::new(value) -> value
            ("Box" | "Rc" | "Arc" | "RefCell" | "Cell", "new") => {
                if let Some(arg) = args.first() {
                    self.compile_expr(arg)
                } else {
                    self.undefined_expr()
                }
            }
            // Mutex::new(value), RwLock::new(value) -> { value, locked: false }
            ("Mutex" | "RwLock", "new") => {
                if let Some(arg) = args.first() {
                    self.compile_expr(arg)
                } else {
                    self.undefined_expr()
                }
            }
            // Default: return undefined (shouldn't happen)
            _ => self.undefined_expr(),
        }
    }

    /// Get the user-defined type name from a resolved type (if it's a struct or enum)
    fn get_user_defined_type_name(&self, ty: &ResolvedType<'id>) -> Option<String> {
        match ty {
            ResolvedType::Named(named) => Some(named.name.clone()),
            ResolvedType::Reference(ref_ty) => self.get_user_defined_type_name(&ref_ty.element_type),
            _ => None,
        }
    }

    /// Check if a method is a user-defined method on a struct/enum
    fn is_user_defined_method(&self, type_name: &str, method_name: &str) -> bool {
        // Check if there's a function with owner_type matching this type
        for (_, info) in self.module.symbol_table.iter() {
            if let SymbolInfo::Function { name, owner_type: Some(owner), .. } = info {
                if owner == type_name && name == method_name {
                    return true;
                }
            }
        }
        false
    }

    /// Find the owner type for a method by looking it up in the symbol table
    fn find_method_owner_type(&self, method_name: &str) -> Option<String> {
        for (_, info) in self.module.symbol_table.iter() {
            if let SymbolInfo::Function { name, owner_type: Some(owner), .. } = info {
                if name == method_name {
                    return Some(owner.clone());
                }
            }
        }
        None
    }

    /// Generate a namespace-style method call: TypeName.methodName(receiver, ...args)
    fn namespace_method_call(
        &self,
        type_name: &str,
        method_name: &str,
        receiver: Expr,
        mut args: Vec<ExprOrSpread>,
    ) -> Expr {
        let ts_method_name = escape_reserved_word(&method_name.to_case(Case::Snake));

        // Prepend receiver as first argument (self)
        args.insert(0, ExprOrSpread {
            spread: None,
            expr: Box::new(receiver),
        });

        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(Expr::Ident(Ident::new(
                    type_name.into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                prop: MemberProp::Ident(IdentName::new(ts_method_name.into(), DUMMY_SP)),
            }))),
            args,
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }
}

/// Escapes TypeScript/JavaScript reserved words
fn escape_reserved_word(name: &str) -> String {
    match name {
        // Special case: "new" becomes "make" (more idiomatic)
        "new" => "make".to_string(),
        // Other keywords get underscore suffix
        "delete" | "typeof" | "void" | "in" | "instanceof" | "this" | "super" | "class"
        | "extends" | "const" | "let" | "var" | "function" | "return" | "if" | "else"
        | "for" | "while" | "do" | "switch" | "case" | "break" | "continue" | "default"
        | "throw" | "try" | "catch" | "finally" | "with" | "yield" | "async" | "await"
        | "import" | "export" | "static" | "public" | "private" | "protected"
        | "implements" | "interface" | "package" | "enum" | "null" | "true" | "false"
        | "undefined" | "debugger" => format!("{}_", name),
        _ => name.to_string(),
    }
}
