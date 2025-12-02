//! Expression code generation - translates ResolvedExpression to SWC AST

mod expr_assign;
mod expr_binary;
mod expr_block;
mod expr_closure;
mod expr_constructor;
mod expr_enum;
mod expr_for;
mod expr_function;
mod expr_if;
mod expr_literal;
mod expr_loop;
mod expr_macro;
mod expr_match;
mod expr_method;
mod expr_try;
mod expr_unary;
mod expr_while;
mod helpers;

use crate::semantic::{
    EnumVariant, EnumVariantKind, JsGlobalConstant, ResolvedExpression, ResolvedExpressionKind,
    SymbolId, SymbolInfo,
};
use convert_case::{Case, Casing};
use swc_common::{DUMMY_SP, SyntaxContext};
use swc_ecma_ast::{
    ArrowExpr, BinExpr, BinaryOp, BlockStmt, BlockStmtOrExpr, CallExpr, Callee, Expr, ExprOrSpread,
    Ident, IdentName, Lit, MemberExpr, MemberProp, Number, ObjectLit, ParenExpr, PropOrSpread,
    Stmt, Str, TsConstAssertion, UnaryExpr, UnaryOp,
};

pub(super) use super::Codegen;

impl<'a, 'id> Codegen<'a, 'id> {
    /// Compile a resolved expression into an SWC expression
    pub(crate) fn compile_expr(&self, expr: &ResolvedExpression<'id>) -> Expr {
        match &expr.kind {
            ResolvedExpressionKind::Literal(lit) => {
                self.compile_literal(lit, Some(&expr.resolved_type))
            }
            ResolvedExpressionKind::Variable(id) => {
                if let Some(info) = self.module.symbol_table.get(*id) {
                    match info {
                        SymbolInfo::Variable { name, .. } => {
                            // Preserve SCREAMING_SNAKE_CASE for constants
                            let ts_name = if name.chars().all(|c| c.is_uppercase() || c == '_' || c.is_numeric()) {
                                name.clone()
                            } else {
                                name.to_case(Case::Camel)
                            };
                            Expr::Ident(Ident::new(
                                ts_name.into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ))
                        }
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
            ResolvedExpressionKind::ArrayLiteral(elements) => {
                self.compile_array_literal(elements, &expr.resolved_type)
            }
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
                enum_id,
                enum_name: _,
                variant_name,
                variant_kind,
            } => self.compile_enum_variant_literal(*enum_id, variant_name, variant_kind),
            ResolvedExpressionKind::StdTypeConstructor {
                type_name,
                method_name,
                args,
            } => self.compile_std_type_constructor(type_name, method_name, args, &expr.resolved_type),
            ResolvedExpressionKind::PreludeEnumVariant {
                enum_name,
                variant_name,
                args,
            } => self.compile_prelude_enum_variant(enum_name, variant_name, args),
            ResolvedExpressionKind::Try(expr) => self.compile_try_expr(expr),
            ResolvedExpressionKind::JsGlobalConstant(constant) => {
                self.compile_js_global_constant(*constant)
            }
        }
    }

    fn compile_js_global_constant(&self, constant: JsGlobalConstant) -> Expr {
        match constant {
            JsGlobalConstant::MathPi => self.math_property("PI"),
            JsGlobalConstant::MathE => self.math_property("E"),
            JsGlobalConstant::MathTau => {
                // TAU = 2 * PI
                Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::Mul,
                    left: Box::new(Expr::Lit(Lit::Num(Number {
                        span: DUMMY_SP,
                        value: 2.0,
                        raw: None,
                    }))),
                    right: Box::new(self.math_property("PI")),
                })
            }
            JsGlobalConstant::MathSqrt2 => self.math_property("SQRT2"),
            JsGlobalConstant::MathLn2 => self.math_property("LN2"),
            JsGlobalConstant::MathLn10 => self.math_property("LN10"),
        }
    }

    fn math_property(&self, prop: &str) -> Expr {
        Expr::Member(MemberExpr {
            span: DUMMY_SP,
            obj: Box::new(Expr::Ident(Ident::new(
                "Math".into(),
                DUMMY_SP,
                SyntaxContext::empty(),
            ))),
            prop: MemberProp::Ident(IdentName::new(prop.into(), DUMMY_SP)),
        })
    }

    fn convert_to_bigint(&self, expr: Expr) -> Expr {
        // If it's already a number literal, we could make it a bigint literal,
        // but wrapping in BigInt() is safer and general
        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Ident(Ident::new(
                "BigInt".into(),
                DUMMY_SP,
                SyntaxContext::empty(),
            )))),
            args: vec![ExprOrSpread {
                spread: None,
                expr: Box::new(expr),
            }],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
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
        use crate::semantic::ResolvedExpressionKind;

        let base_expr = self.compile_expr(base);

        // Handle tuple index (e.g., m[(1, 2)] for Matrix types)
        // This expands to chained indexing: m[0][1][2]
        // where 0 accesses the inner array field, then 1 and 2 are row/col indices
        if let ResolvedExpressionKind::TupleLiteral(tuple_elements) = &index.kind {
            // Start with base[0] to access the inner array field
            let mut result = Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(base_expr),
                prop: MemberProp::Computed(swc_ecma_ast::ComputedPropName {
                    span: DUMMY_SP,
                    expr: Box::new(Expr::Lit(Lit::Num(Number {
                        span: DUMMY_SP,
                        value: 0.0,
                        raw: None,
                    }))),
                }),
            });

            // Chain each tuple element as an index: [row][col]
            for elem in tuple_elements {
                let elem_expr = self.compile_expr(elem);
                result = Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(result),
                    prop: MemberProp::Computed(swc_ecma_ast::ComputedPropName {
                        span: DUMMY_SP,
                        expr: Box::new(elem_expr),
                    }),
                });
            }

            return result;
        }

        // Standard single-value index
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

    pub(crate) fn undefined_expr(&self) -> Expr {
        Expr::Ident(Ident::new(
            "undefined".into(),
            DUMMY_SP,
            SyntaxContext::empty(),
        ))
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
                // Wrap condition in parentheses to ensure correct precedence: !(cond) not !cond
                arg: Box::new(Expr::Paren(ParenExpr {
                    span: DUMMY_SP,
                    expr: Box::new(condition),
                })),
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

    /// Compile tuple struct literal: Cents(100) -> { 0: 100 }
    fn compile_tuple_struct_literal(
        &self,
        _struct_name: &str,
        fields: &[ResolvedExpression<'id>],
    ) -> Expr {
        let mut props: Vec<PropOrSpread> = vec![];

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
    /// For simple enums (all unit variants): TrafficLight::Red -> "Red"
    fn compile_enum_variant_literal(
        &self,
        enum_id: SymbolId,
        variant_name: &str,
        variant_kind: &EnumVariantKind<'id>,
    ) -> Expr {
        // Check if this is a simple enum (all unit variants)
        // If so, unit variants should be string literals, not objects
        if matches!(variant_kind, EnumVariantKind::Unit) {
            if let Some(symbol) = self.module.symbol_table.get(enum_id) {
                if let SymbolInfo::Enum { variants, .. } = symbol {
                    let is_simple_enum = variants.values().all(|v| matches!(v, EnumVariant::Unit));
                    if is_simple_enum {
                        // Return just the string literal for simple enums
                        return Expr::Lit(Lit::Str(Str {
                            span: DUMMY_SP,
                            value: variant_name.into(),
                            raw: None,
                        }));
                    }
                }
            }
        }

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
                // Unit variant for complex enum: { tag: "Quit" }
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

        // Wrap in `as const` to preserve literal types for discriminated unions
        Expr::TsConstAssertion(TsConstAssertion {
            span: DUMMY_SP,
            expr: Box::new(Expr::Object(ObjectLit {
                span: DUMMY_SP,
                props,
            })),
        })
    }
}
