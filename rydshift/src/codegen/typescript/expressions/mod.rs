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

use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{EnumVariant, PrimitiveType, ResolvedType, SymbolId, SymbolInfo};
use crate::semantic::{EnumVariantKind, JsGlobalConstant, ResolvedExpression, ResolvedExpressionKind};
use convert_case::{Case, Casing};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    ArrowExpr, AwaitExpr, BinExpr, BinaryOp, BlockStmt, BlockStmtOrExpr, CallExpr, Callee, Expr,
    ExprOrSpread, Ident, IdentName, Lit, MemberExpr, MemberProp, Number, ObjectLit, ParenExpr,
    PropOrSpread, Stmt, Str, TsConstAssertion, TsTypeParamInstantiation, UnaryExpr, UnaryOp,
};

pub(super) use super::TsCodegen;
use super::shim_tracker::ShimType;

impl<'a> TsCodegen<'a> {
    /// Compile a resolved expression into an SWC expression
    pub(crate) fn compile_expr(&self, expr: &ResolvedExpression) -> Expr {
        match &expr.kind {
            ResolvedExpressionKind::Literal(lit) => {
                self.compile_literal(lit, Some(&expr.resolved_type))
            }
            ResolvedExpressionKind::Variable(id) => {
                if let Some(info) = self.module.symbol_table.get(*id) {
                    match info {
                        SymbolInfo::Variable { name, .. } => {
                            // Preserve SCREAMING_SNAKE_CASE for constants
                            let ts_name = if name
                                .chars()
                                .all(|c| c.is_uppercase() || c == '_' || c.is_numeric())
                            {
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
            } => self.compile_struct_literal(*struct_id, fields, &expr.resolved_type),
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
            ResolvedExpressionKind::Dereference { inner, semantics } => {
                use crate::registry::DereferenceSemantics;
                match semantics {
                    DereferenceSemantics::Move => {
                        // Move: just access the value (JS doesn't track ownership)
                        self.compile_expr(inner)
                    }
                    DereferenceSemantics::Copy => {
                        // Copy: create a shallow copy via object spread
                        let inner_expr = self.compile_expr(inner);
                        // Wrap in { ...expr } for object spread
                        Expr::Object(ObjectLit {
                            span: DUMMY_SP,
                            props: vec![PropOrSpread::Spread(swc_core::ecma::ast::SpreadElement {
                                dot3_token: DUMMY_SP,
                                expr: Box::new(inner_expr),
                            })],
                        })
                    }
                }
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
                struct_id,
                struct_name,
                fields,
            } => self.compile_tuple_struct_literal(
                *struct_id,
                struct_name,
                fields,
                &expr.resolved_type,
            ),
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
            } => {
                self.compile_std_type_constructor(type_name, method_name, args, &expr.resolved_type)
            }
            ResolvedExpressionKind::PreludeEnumVariant {
                enum_name,
                variant_name,
                args,
            } => self.compile_prelude_enum_variant(enum_name, variant_name, args),
            ResolvedExpressionKind::Try(expr) => self.compile_try_expr(expr),
            ResolvedExpressionKind::JsGlobalConstant(constant) => {
                self.compile_js_global_constant(*constant)
            }
            ResolvedExpressionKind::Range {
                start,
                end,
                inclusive,
            } => self.compile_range_expr(
                start.as_deref(),
                end.as_deref(),
                *inclusive,
                &expr.resolved_type,
            ),
            ResolvedExpressionKind::Await(inner) => self.compile_await_expr(inner),
            ResolvedExpressionKind::StdFunctionCall { path, args } => {
                self.compile_std_function_call(path, args)
            }
            ResolvedExpressionKind::StdConstant { path } => self.compile_std_constant(path),
            ResolvedExpressionKind::WebApiCall {
                global_name,
                method_name,
                args,
            } => self.compile_web_api_call(global_name, method_name, args),
        }
    }

    /// Compile a standalone function call from stdlib/external crate (e.g., std::mem::drop)
    fn compile_std_function_call(
        &self,
        path: &str,
        args: &[ResolvedExpression],
    ) -> Expr {
        let compiled_args: Vec<ExprOrSpread> = args
            .iter()
            .map(|arg| ExprOrSpread {
                spread: None,
                expr: Box::new(self.compile_expr(arg)),
            })
            .collect();

        // Handle common stdlib functions with JavaScript equivalents
        match path {
            // std::mem functions
            "std::mem::drop" => {
                // drop() is a no-op in JavaScript - just evaluate the expression
                if let Some(arg) = compiled_args.into_iter().next() {
                    *arg.expr
                } else {
                    self.undefined_expr()
                }
            }
            "std::mem::swap" => {
                // swap(&mut a, &mut b) -> [a, b] = [b, a] (requires IIFE for expression context)
                // For now, just compile as undefined (swap is typically used as statement)
                self.undefined_expr()
            }
            "std::mem::take" | "std::mem::replace" => {
                // take/replace need IIFE - just return the first arg for now
                if let Some(arg) = compiled_args.into_iter().next() {
                    *arg.expr
                } else {
                    self.undefined_expr()
                }
            }

            // std::cmp functions
            "std::cmp::max" | "core::cmp::max" => {
                self.static_method_call("Math", "max", compiled_args, None)
            }
            "std::cmp::min" | "core::cmp::min" => {
                self.static_method_call("Math", "min", compiled_args, None)
            }

            // std::convert functions
            "std::convert::identity" | "core::convert::identity" => {
                if let Some(arg) = compiled_args.into_iter().next() {
                    *arg.expr
                } else {
                    self.undefined_expr()
                }
            }

            // Default: generate a qualified call (may need import handling)
            _ => {
                // Convert path to JavaScript identifier (e.g., std::mem::drop -> std_mem_drop)
                // For now, just use the last segment
                let func_name = path.split("::").last().unwrap_or(path);
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Ident(Ident::new(
                        func_name.to_case(Case::Camel).into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    )))),
                    args: compiled_args,
                    type_args: None,
                    ctxt: SyntaxContext::empty(),
                })
            }
        }
    }

    /// Compile a Web API call from the mirror library.
    /// Converts Rust snake_case module calls to JavaScript global method calls.
    /// e.g., `document::get_element_by_id("x")` -> `document.getElementById("x")`
    fn compile_web_api_call(
        &self,
        global_name: &str,
        method_name: &str,
        args: &[ResolvedExpression],
    ) -> Expr {
        let compiled_args: Vec<ExprOrSpread> = args
            .iter()
            .map(|arg| ExprOrSpread {
                spread: None,
                expr: Box::new(self.compile_expr(arg)),
            })
            .collect();

        // Convert snake_case method name to camelCase
        let js_method_name = method_name.to_case(Case::Camel);

        // Create: global.method(args)
        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(Expr::Ident(Ident::new(
                    global_name.into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                prop: MemberProp::Ident(IdentName::new(js_method_name.into(), DUMMY_SP)),
            }))),
            args: compiled_args,
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    /// Compile a stdlib constant (e.g., std::f64::consts::PI)
    fn compile_std_constant(&self, path: &str) -> Expr {
        match path {
            // Math constants
            "std::f64::consts::PI" | "core::f64::consts::PI" | "f64::consts::PI" => {
                self.math_property("PI")
            }
            "std::f64::consts::E" | "core::f64::consts::E" | "f64::consts::E" => {
                self.math_property("E")
            }
            "std::f64::consts::TAU" | "core::f64::consts::TAU" | "f64::consts::TAU" => {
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
            "std::f64::consts::SQRT_2" | "core::f64::consts::SQRT_2" | "f64::consts::SQRT_2" => {
                self.math_property("SQRT2")
            }
            "std::f64::consts::LN_2" | "core::f64::consts::LN_2" | "f64::consts::LN_2" => {
                self.math_property("LN2")
            }
            "std::f64::consts::LN_10" | "core::f64::consts::LN_10" | "f64::consts::LN_10" => {
                self.math_property("LN10")
            }

            // Integer max/min values
            "i8::MAX" | "std::i8::MAX" => self.number_literal(i8::MAX as f64),
            "i8::MIN" | "std::i8::MIN" => self.number_literal(i8::MIN as f64),
            "i16::MAX" | "std::i16::MAX" => self.number_literal(i16::MAX as f64),
            "i16::MIN" | "std::i16::MIN" => self.number_literal(i16::MIN as f64),
            "i32::MAX" | "std::i32::MAX" => self.number_literal(i32::MAX as f64),
            "i32::MIN" | "std::i32::MIN" => self.number_literal(i32::MIN as f64),
            "u8::MAX" | "std::u8::MAX" => self.number_literal(u8::MAX as f64),
            "u16::MAX" | "std::u16::MAX" => self.number_literal(u16::MAX as f64),
            "u32::MAX" | "std::u32::MAX" => self.number_literal(u32::MAX as f64),
            "usize::MAX" | "std::usize::MAX" => {
                // Use Number.MAX_SAFE_INTEGER for usize
                Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(Expr::Ident(Ident::new(
                        "Number".into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ))),
                    prop: MemberProp::Ident(IdentName::new("MAX_SAFE_INTEGER".into(), DUMMY_SP)),
                })
            }

            // Float special values
            "f64::INFINITY" | "std::f64::INFINITY" => Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(Expr::Ident(Ident::new(
                    "Number".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                prop: MemberProp::Ident(IdentName::new("POSITIVE_INFINITY".into(), DUMMY_SP)),
            }),
            "f64::NEG_INFINITY" | "std::f64::NEG_INFINITY" => Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(Expr::Ident(Ident::new(
                    "Number".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                prop: MemberProp::Ident(IdentName::new("NEGATIVE_INFINITY".into(), DUMMY_SP)),
            }),
            "f64::NAN" | "std::f64::NAN" => Expr::Ident(Ident::new(
                "NaN".into(),
                DUMMY_SP,
                SyntaxContext::empty(),
            )),

            // Default: use undefined
            _ => self.undefined_expr(),
        }
    }

    /// Create a number literal expression
    fn number_literal(&self, value: f64) -> Expr {
        Expr::Lit(Lit::Num(Number {
            span: DUMMY_SP,
            value,
            raw: None,
        }))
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

    /// Compile an await expression: `await <inner>`
    fn compile_await_expr(&self, inner: &ResolvedExpression) -> Expr {
        Expr::Await(AwaitExpr {
            span: DUMMY_SP,
            arg: Box::new(self.compile_expr(inner)),
        })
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

    /// Generate a static method call like `Vec.range(...)` or `Math.abs(...)`
    fn static_method_call(
        &self,
        class_name: &str,
        method: &str,
        args: Vec<ExprOrSpread>,
        type_args: Option<Box<TsTypeParamInstantiation>>,
    ) -> Expr {
        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(Expr::Ident(Ident::new(
                    class_name.into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                prop: MemberProp::Ident(IdentName::new(method.into(), DUMMY_SP)),
            }))),
            args,
            type_args,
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

    fn compile_field_access(&self, base: &ResolvedExpression, field_name: &str) -> Expr {
        let base_expr = self.compile_expr(base);

        // Check if field_name is a numeric index (tuple access like .0, .1)
        if let Ok(index) = field_name.parse::<usize>() {
            // Use bracket notation for numeric indices: tuple[0] instead of tuple.0
            Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(base_expr),
                prop: MemberProp::Computed(swc_core::ecma::ast::ComputedPropName {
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
        base: &ResolvedExpression,
        index: &ResolvedExpression,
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
                prop: MemberProp::Computed(swc_core::ecma::ast::ComputedPropName {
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
                    prop: MemberProp::Computed(swc_core::ecma::ast::ComputedPropName {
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
            prop: MemberProp::Computed(swc_core::ecma::ast::ComputedPropName {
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
        let throw_stmt = Stmt::Throw(swc_core::ecma::ast::ThrowStmt {
            span: DUMMY_SP,
            arg: Box::new(Expr::New(swc_core::ecma::ast::NewExpr {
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
        let throw_stmt = Stmt::Throw(swc_core::ecma::ast::ThrowStmt {
            span: DUMMY_SP,
            arg: Box::new(Expr::New(swc_core::ecma::ast::NewExpr {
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

        let if_stmt = Stmt::If(swc_core::ecma::ast::IfStmt {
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

    /// Compile tuple struct literal: Cents(100) -> { 0: 100 } as Cents
    fn compile_tuple_struct_literal(
        &self,
        struct_id: SymbolId,
        _struct_name: &str,
        fields: &[ResolvedExpression],
        resolved_type: &ResolvedType,
    ) -> Expr {
        // Get field types from symbol table
        let field_types: Vec<ResolvedType> = if let Some(SymbolInfo::Struct {
            fields: struct_fields,
            ..
        }) = self.module.symbol_table.get(struct_id)
        {
            struct_fields.iter().map(|(_, ty)| ty.clone()).collect()
        } else {
            vec![]
        };

        let mut props: Vec<PropOrSpread> = vec![];

        // Add numbered fields, wrapping bigint values with BigInt() and Vec fields with Vec.from()
        for (idx, value) in fields.iter().enumerate() {
            // Use the expression's resolved_type first (already substituted), fall back to symbol table
            let expr_type = &value.resolved_type;
            let field_type = field_types.get(idx);

            // Check if this field should be bigint but the value is a number literal
            let field_is_bigint = field_type
                .is_some_and(|ty| matches!(ty, ResolvedType::Primitive(PrimitiveType::BigInt)));

            // Check if the expression type is Vec<T> or Array - if so, compile with Vec context for proper nesting
            // Note: ResolvedType::Array is compiled to Vec<T> in TypeScript
            // Use expr_type (which has generics substituted) instead of field_type from symbol table
            let is_vec_or_array = matches!(expr_type, ResolvedType::Generic(g) if g.base.name == "Vec")
                || matches!(expr_type, ResolvedType::Array { .. });

            let compiled_value = if is_vec_or_array {
                // Compile array literal with Vec type context (handles nested Vec<Vec<T>>)
                if let ResolvedExpressionKind::ArrayLiteral(elements) = &value.kind {
                    // Convert Array type to a pseudo-Vec type for compile_array_literal
                    let vec_type = self.array_to_vec_type(expr_type);
                    self.compile_array_literal(elements, &vec_type)
                } else {
                    self.compile_expr(value)
                }
            } else {
                self.compile_expr(value)
            };

            let final_value = if field_is_bigint && !self.is_bigint_expr(&compiled_value) {
                // Wrap with BigInt()
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Ident(Ident::new(
                        "BigInt".into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    )))),
                    args: vec![ExprOrSpread {
                        spread: None,
                        expr: Box::new(compiled_value),
                    }],
                    type_args: None,
                    ctxt: SyntaxContext::empty(),
                })
            } else {
                compiled_value
            };

            props.push(PropOrSpread::Prop(Box::new(swc_core::ecma::ast::Prop::KeyValue(
                swc_core::ecma::ast::KeyValueProp {
                    key: swc_core::ecma::ast::PropName::Num(Number {
                        span: DUMMY_SP,
                        value: idx as f64,
                        raw: None,
                    }),
                    value: Box::new(final_value),
                },
            ))));
        }

        let obj_lit = Expr::Object(ObjectLit {
            span: DUMMY_SP,
            props,
        });

        // Use type compiler to generate the full type with generics
        let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
        let ts_type = type_compiler.compile(resolved_type);

        // Wrap with type assertion: { 0: val } as StructName<T>
        Expr::TsAs(swc_core::ecma::ast::TsAsExpr {
            span: DUMMY_SP,
            expr: Box::new(obj_lit),
            type_ann: Box::new(ts_type),
        })
    }

    /// Check if an expression is already a bigint (BigInt call or bigint literal)
    fn is_bigint_expr(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Call(call) => {
                if let Callee::Expr(callee_expr) = &call.callee
                    && let Expr::Ident(ident) = callee_expr.as_ref() {
                        return ident.sym.as_ref() == "BigInt";
                    }
                false
            }
            Expr::Lit(Lit::BigInt(_)) => true,
            _ => false,
        }
    }

    /// Compile enum variant literal: Message::Move { x, y } -> { tag: "Move", x, y }
    /// For simple enums (all unit variants): TrafficLight::Red -> "Red"
    fn compile_enum_variant_literal(
        &self,
        enum_id: SymbolId,
        variant_name: &str,
        variant_kind: &EnumVariantKind,
    ) -> Expr {
        // Check if this is a simple enum (all unit variants)
        // If so, unit variants should be string literals, not objects
        if matches!(variant_kind, EnumVariantKind::Unit)
            && let Some(symbol) = self.module.symbol_table.get(enum_id)
                && let SymbolInfo::Enum { variants, .. } = symbol {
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

        let mut props: Vec<PropOrSpread> = vec![
            // Add the discriminant tag
            PropOrSpread::Prop(Box::new(swc_core::ecma::ast::Prop::KeyValue(
                swc_core::ecma::ast::KeyValueProp {
                    key: swc_core::ecma::ast::PropName::Ident(IdentName::new("tag".into(), DUMMY_SP)),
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
                    props.push(PropOrSpread::Prop(Box::new(swc_core::ecma::ast::Prop::KeyValue(
                        swc_core::ecma::ast::KeyValueProp {
                            key: swc_core::ecma::ast::PropName::Num(Number {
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
                    props.push(PropOrSpread::Prop(Box::new(swc_core::ecma::ast::Prop::KeyValue(
                        swc_core::ecma::ast::KeyValueProp {
                            key: swc_core::ecma::ast::PropName::Ident(IdentName::new(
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

    /// Compile a range expression (e.g., 0..10, 0..=9)
    /// For Vec types: Vec.range(start, end, inclusive) or Vec.rangeBigInt(start, end, inclusive)
    /// For arrays: Array.from({ length: N }, (_, i) => start + i)
    pub(crate) fn compile_range_expr(
        &self,
        start: Option<&ResolvedExpression>,
        end: Option<&ResolvedExpression>,
        inclusive: bool,
        resolved_type: &ResolvedType,
    ) -> Expr {
        use crate::registry::PrimitiveType;

        // Check if target type is Vec
        let is_vec = matches!(resolved_type, ResolvedType::Generic(g) if g.base.name == "Vec");

        // Check if the range produces BigInt values
        let is_bigint = match resolved_type {
            ResolvedType::Slice(elem)
            | ResolvedType::Array {
                element_type: elem, ..
            } => {
                matches!(
                    elem.as_ref(),
                    ResolvedType::Primitive(PrimitiveType::BigInt)
                )
            }
            ResolvedType::Generic(g) if g.base.name == "Vec" => {
                g.params.first().is_some_and(|p| {
                    matches!(
                        p,
                        crate::registry::GenericParam::Type(ResolvedType::Primitive(
                            PrimitiveType::BigInt
                        ))
                    )
                })
            }
            _ => {
                start.is_some_and(|s| {
                    matches!(
                        &s.resolved_type,
                        ResolvedType::Primitive(PrimitiveType::BigInt)
                    )
                }) || end.is_some_and(|e| {
                    matches!(
                        &e.resolved_type,
                        ResolvedType::Primitive(PrimitiveType::BigInt)
                    )
                })
            }
        };

        // If no end, return empty array/Vec
        let Some(end) = end else {
            if is_vec {
                self.shim_tracker().mark_used(ShimType::Vec);
                return self.static_method_call("Vec", "new", vec![], None);
            }
            return Expr::Array(swc_core::ecma::ast::ArrayLit {
                span: DUMMY_SP,
                elems: vec![],
            });
        };

        // Compile start and end expressions
        let start_expr = start.map(|s| self.compile_expr(s)).unwrap_or_else(|| {
            if is_bigint {
                self.wrap_in_bigint(Expr::Lit(Lit::Num(Number {
                    span: DUMMY_SP,
                    value: 0.0,
                    raw: None,
                })))
            } else {
                Expr::Lit(Lit::Num(Number {
                    span: DUMMY_SP,
                    value: 0.0,
                    raw: None,
                }))
            }
        });
        let end_expr = self.compile_expr(end);

        // For Vec, use Vec.range() or Vec.rangeBigInt()
        if is_vec {
            self.shim_tracker().mark_used(ShimType::Vec);
            let method_name = if is_bigint { "rangeBigInt" } else { "range" };
            let inclusive_arg = Expr::Lit(Lit::Bool(swc_core::ecma::ast::Bool {
                span: DUMMY_SP,
                value: inclusive,
            }));
            return self.static_method_call(
                "Vec",
                method_name,
                vec![
                    ExprOrSpread {
                        spread: None,
                        expr: Box::new(start_expr),
                    },
                    ExprOrSpread {
                        spread: None,
                        expr: Box::new(end_expr),
                    },
                    ExprOrSpread {
                        spread: None,
                        expr: Box::new(inclusive_arg),
                    },
                ],
                None,
            );
        }

        // For plain arrays, use Array.from
        self.compile_array_range(start_expr, end_expr, inclusive, is_bigint)
    }

    /// Compile a range to Array.from({ length: N }, (_, i) => start + i)
    fn compile_array_range(
        &self,
        start_expr: Expr,
        end_expr: Expr,
        inclusive: bool,
        is_bigint: bool,
    ) -> Expr {
        // Calculate length
        let length_expr = if is_bigint {
            let diff = Expr::Call(CallExpr {
                span: DUMMY_SP,
                callee: Callee::Expr(Box::new(Expr::Ident(Ident::new(
                    "Number".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                )))),
                args: vec![ExprOrSpread {
                    spread: None,
                    expr: Box::new(Expr::Bin(BinExpr {
                        span: DUMMY_SP,
                        op: BinaryOp::Sub,
                        left: Box::new(end_expr),
                        right: Box::new(start_expr.clone()),
                    })),
                }],
                type_args: None,
                ctxt: SyntaxContext::empty(),
            });
            if inclusive {
                Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::Add,
                    left: Box::new(diff),
                    right: Box::new(Expr::Lit(Lit::Num(Number {
                        span: DUMMY_SP,
                        value: 1.0,
                        raw: None,
                    }))),
                })
            } else {
                diff
            }
        } else {
            let diff = Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::Sub,
                left: Box::new(end_expr),
                right: Box::new(start_expr.clone()),
            });
            if inclusive {
                Expr::Bin(BinExpr {
                    span: DUMMY_SP,
                    op: BinaryOp::Add,
                    left: Box::new(Expr::Paren(ParenExpr {
                        span: DUMMY_SP,
                        expr: Box::new(diff),
                    })),
                    right: Box::new(Expr::Lit(Lit::Num(Number {
                        span: DUMMY_SP,
                        value: 1.0,
                        raw: None,
                    }))),
                })
            } else {
                diff
            }
        };

        // Build mapper body
        let index_expr = Expr::Ident(Ident::new("__i".into(), DUMMY_SP, SyntaxContext::empty()));
        let mapper_body = if is_bigint {
            Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::Add,
                left: Box::new(self.wrap_in_bigint(start_expr)),
                right: Box::new(self.wrap_in_bigint(index_expr)),
            })
        } else {
            Expr::Bin(BinExpr {
                span: DUMMY_SP,
                op: BinaryOp::Add,
                left: Box::new(start_expr),
                right: Box::new(index_expr),
            })
        };

        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                span: DUMMY_SP,
                obj: Box::new(Expr::Ident(Ident::new(
                    "Array".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                prop: MemberProp::Ident(IdentName::new("from".into(), DUMMY_SP)),
            }))),
            args: vec![
                ExprOrSpread {
                    spread: None,
                    expr: Box::new(Expr::Object(ObjectLit {
                        span: DUMMY_SP,
                        props: vec![PropOrSpread::Prop(Box::new(swc_core::ecma::ast::Prop::KeyValue(
                            swc_core::ecma::ast::KeyValueProp {
                                key: swc_core::ecma::ast::PropName::Ident(IdentName::new(
                                    "length".into(),
                                    DUMMY_SP,
                                )),
                                value: Box::new(length_expr),
                            },
                        )))],
                    })),
                },
                ExprOrSpread {
                    spread: None,
                    expr: Box::new(Expr::Arrow(ArrowExpr {
                        span: DUMMY_SP,
                        params: vec![
                            swc_core::ecma::ast::Pat::Ident(swc_core::ecma::ast::BindingIdent {
                                id: Ident::new("_".into(), DUMMY_SP, SyntaxContext::empty()),
                                type_ann: None,
                            }),
                            swc_core::ecma::ast::Pat::Ident(swc_core::ecma::ast::BindingIdent {
                                id: Ident::new("__i".into(), DUMMY_SP, SyntaxContext::empty()),
                                type_ann: None,
                            }),
                        ],
                        body: Box::new(BlockStmtOrExpr::Expr(Box::new(mapper_body))),
                        is_async: false,
                        is_generator: false,
                        type_params: None,
                        return_type: None,
                        ctxt: SyntaxContext::empty(),
                    })),
                },
            ],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    /// Wrap an expression in BigInt()
    fn wrap_in_bigint(&self, expr: Expr) -> Expr {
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

    /// Convert a ResolvedType::Array to a pseudo-Vec type for compile_array_literal
    /// This is needed because Array types are compiled to Vec<T> in TypeScript,
    /// but the semantic analyzer stores them as Array types.
    fn array_to_vec_type(&self, ty: &ResolvedType) -> ResolvedType {
        use crate::registry::{GenericParam, GenericType, NamedType};

        match ty {
            ResolvedType::Array { element_type, .. } => {
                // Recursively convert nested arrays
                let inner = self.array_to_vec_type(element_type);
                ResolvedType::Generic(GenericType {
                    base: Box::new(NamedType {
                        name: "Vec".to_string(),
                        id: SymbolId::stdlib_placeholder(),
                        module: self.module.id,
                    }),
                    params: vec![GenericParam::Type(inner)],
                })
            }
            ResolvedType::Generic(g) if g.base.name == "Vec" => {
                // Already a Vec, just return as-is
                ty.clone()
            }
            _ => ty.clone(),
        }
    }
}
