use super::TsCodegen;
use crate::codegen::Codegen;
use crate::codegen::typescript::shim_tracker::ShimType;
use crate::semantic::{ResolvedExpression, ResolvedExpressionKind, ResolvedLiteral};
use convert_case::{Case, Casing};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    ArrayLit, ArrowExpr, BinExpr, BinaryOp, BlockStmt, BlockStmtOrExpr, CallExpr, Callee, CondExpr,
    Expr, ExprOrSpread, ExprStmt, Ident, IdentName, Lit, MemberExpr, MemberProp, ParenExpr,
    ReturnStmt, Stmt, Str, TsKeywordType, TsKeywordTypeKind, TsType, TsTypeParamInstantiation,
};

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_macro_call(
        &self,
        name: &str,
        format_string: Option<&str>,
        args: &[ResolvedExpression],
    ) -> Expr {
        match name {
            // format!("template {}", arg) -> template literal or string concat
            "format" => self.compile_format_macro(format_string, args),

            // vec![a, b, c] -> Vec.from<T>([a, b, c])
            "vec" => {
                self.shim_tracker().mark_used(ShimType::Vec);

                let elems: Vec<Option<ExprOrSpread>> = args
                    .iter()
                    .map(|e| {
                        Some(ExprOrSpread {
                            spread: None,
                            expr: Box::new(self.compile_expr(e)),
                        })
                    })
                    .collect();

                let array_expr = Expr::Array(ArrayLit {
                    span: DUMMY_SP,
                    elems,
                });

                // Infer element type from first arg, or use unknown
                let elem_ts_type = if let Some(first) = args.first()
                    && first.resolved_type != crate::registry::ResolvedType::Unknown
                {
                    use crate::codegen::typescript::types::TypeCompiler;
                    let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
                    type_compiler.compile(&first.resolved_type)
                } else {
                    // Empty vec or unresolved type - use unknown type
                    TsType::TsKeywordType(TsKeywordType {
                        span: DUMMY_SP,
                        kind: TsKeywordTypeKind::TsUnknownKeyword,
                    })
                };

                // Generate: Vec.from<T>([...])
                Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                        span: DUMMY_SP,
                        obj: Box::new(Expr::Ident(Ident::new(
                            "Vec".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        prop: MemberProp::Ident(IdentName::new("from".into(), DUMMY_SP)),
                    }))),
                    args: vec![ExprOrSpread {
                        spread: None,
                        expr: Box::new(array_expr),
                    }],
                    type_args: Some(Box::new(TsTypeParamInstantiation {
                        span: DUMMY_SP,
                        params: vec![Box::new(elem_ts_type)],
                    })),
                    ctxt: SyntaxContext::empty(),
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
                    // optimizing for constant true
                    if let ResolvedExpressionKind::Literal(ResolvedLiteral::Bool(true)) = first.kind
                    {
                        return self.undefined_expr();
                    }

                    let condition = self.compile_expr(first);
                    // Check if there's a second argument (the message)
                    let msg = if let Some(msg_arg) = args.get(1) {
                        // Use the second argument as the message
                        self.compile_expr(msg_arg)
                    } else {
                        // Default message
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

            // dbg!(expr) -> ((__v) => { console.log(__v); return __v; })(expr)
            // Evaluates expr once, logs the value, returns the value
            "dbg" => {
                if let Some(first) = args.first() {
                    let expr = self.compile_expr(first);

                    // Create parameter: __v
                    let param_ident = Ident::new("__dbg".into(), DUMMY_SP, SyntaxContext::empty());

                    // console.log(__v)
                    let log_call = self.console_call("log", Expr::Ident(param_ident.clone()));

                    // Create IIFE: ((__v) => { console.log(__v); return __v; })(expr)
                    Expr::Call(CallExpr {
                        span: DUMMY_SP,
                        callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                            span: DUMMY_SP,
                            expr: Box::new(Expr::Arrow(ArrowExpr {
                                span: DUMMY_SP,
                                params: vec![swc_core::ecma::ast::Pat::Ident(
                                    swc_core::ecma::ast::BindingIdent {
                                        id: param_ident.clone(),
                                        type_ann: None,
                                    },
                                )],
                                body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                                    span: DUMMY_SP,
                                    stmts: vec![
                                        Stmt::Expr(ExprStmt {
                                            span: DUMMY_SP,
                                            expr: Box::new(log_call),
                                        }),
                                        Stmt::Return(ReturnStmt {
                                            span: DUMMY_SP,
                                            arg: Some(Box::new(Expr::Ident(param_ident))),
                                        }),
                                    ],
                                    ctxt: SyntaxContext::empty(),
                                })),
                                is_async: false,
                                is_generator: false,
                                type_params: None,
                                return_type: None,
                                ctxt: SyntaxContext::empty(),
                            })),
                        }))),
                        args: vec![ExprOrSpread {
                            spread: None,
                            expr: Box::new(expr),
                        }],
                        type_args: None,
                        ctxt: SyntaxContext::empty(),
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
        args: &[ResolvedExpression],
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
                compiled_args
                    .into_iter()
                    .reduce(|acc, arg| {
                        Expr::Bin(BinExpr {
                            span: DUMMY_SP,
                            op: BinaryOp::Add,
                            left: Box::new(acc),
                            right: Box::new(arg),
                        })
                    })
                    .unwrap_or_else(|| self.undefined_expr())
            }
        }
    }

    /// Compile a format string with arguments to a template literal
    fn compile_format_string(&self, fmt: &str, args: &[ResolvedExpression]) -> Expr {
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
                    for pc in chars.by_ref() {
                        if pc == '}' {
                            break;
                        }
                        placeholder.push(pc);
                    }

                    // Add the text before this placeholder
                    quasis.push(swc_core::ecma::ast::TplElement {
                        span: DUMMY_SP,
                        tail: false,
                        cooked: Some(current_text.clone().into()),
                        raw: current_text.clone().into(),
                    });
                    current_text.clear();

                    // Add the expression
                    // Parse placeholder: could be "", "0", ":?", "0:?", "name", "name:?", etc.
                    // Split on ':' to separate index/name from format specifier
                    let (index_or_name, format_spec) =
                        if let Some(colon_pos) = placeholder.find(':') {
                            (
                                &placeholder[..colon_pos],
                                Some(&placeholder[colon_pos + 1..]),
                            )
                        } else {
                            (placeholder.as_str(), None)
                        };

                    // Check if it's a debug format specifier
                    let is_debug_format = format_spec.is_some_and(|s| s.contains('?'));

                    // Get the base expression
                    let base_expr = if index_or_name.is_empty() {
                        // Positional: {} or {:?}
                        if arg_idx < args.len() {
                            let e = self.compile_expr(&args[arg_idx]);
                            arg_idx += 1;
                            e
                        } else {
                            self.undefined_expr()
                        }
                    } else if let Ok(idx) = index_or_name.parse::<usize>() {
                        // Numbered: {0}, {1}, {0:?}
                        if idx < args.len() {
                            self.compile_expr(&args[idx])
                        } else {
                            self.undefined_expr()
                        }
                    } else {
                        // Named placeholder - just use as variable name
                        Expr::Ident(Ident::new(
                            index_or_name.to_case(Case::Camel).into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))
                    };

                    // Wrap in debug format if needed
                    let expr = if is_debug_format {
                        self.wrap_in_debug_format(base_expr)
                    } else {
                        base_expr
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
        quasis.push(swc_core::ecma::ast::TplElement {
            span: DUMMY_SP,
            tail: true,
            cooked: Some(current_text.clone().into()),
            raw: current_text.into(),
        });

        // If no expressions, just return a string literal
        if exprs.is_empty() {
            let text = quasis
                .first()
                .map(|q| q.raw.to_string())
                .unwrap_or_default();
            return Expr::Lit(Lit::Str(Str {
                span: DUMMY_SP,
                value: text.into(),
                raw: None,
            }));
        }

        Expr::Tpl(swc_core::ecma::ast::Tpl {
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

    /// Wrap an expression in debug format for {:?} specifier.
    /// For arrays/Vec: generates expr.join(",") to match Rust's comma-separated format.
    /// For other types: just returns the expression (relies on JS template literal coercion).
    fn wrap_in_debug_format(&self, expr: Expr) -> Expr {
        // Generate: Array.isArray(expr) ? expr.join(",") : expr
        // This handles both arrays and non-arrays correctly
        Expr::Cond(CondExpr {
            span: DUMMY_SP,
            test: Box::new(Expr::Call(CallExpr {
                span: DUMMY_SP,
                callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(Expr::Ident(Ident::new(
                        "Array".into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ))),
                    prop: MemberProp::Ident(IdentName::new("isArray".into(), DUMMY_SP)),
                }))),
                args: vec![ExprOrSpread {
                    spread: None,
                    expr: Box::new(expr.clone()),
                }],
                type_args: None,
                ctxt: SyntaxContext::empty(),
            })),
            cons: Box::new(Expr::Call(CallExpr {
                span: DUMMY_SP,
                callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(expr.clone()),
                    prop: MemberProp::Ident(IdentName::new("join".into(), DUMMY_SP)),
                }))),
                args: vec![ExprOrSpread {
                    spread: None,
                    expr: Box::new(Expr::Lit(Lit::Str(Str {
                        span: DUMMY_SP,
                        value: ",".into(),
                        raw: None,
                    }))),
                }],
                type_args: None,
                ctxt: SyntaxContext::empty(),
            })),
            alt: Box::new(expr),
        })
    }
}
