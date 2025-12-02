//! Expression code generation - translates ResolvedExpression to SWC AST

use crate::semantic::{
    ResolvedAssignOp, ResolvedBinaryOp, ResolvedExpression, ResolvedExpressionKind,
    ResolvedLiteral, ResolvedUnaryOp, SymbolInfo,
};
use convert_case::{Case, Casing};
use swc_common::{SyntaxContext, DUMMY_SP};
use swc_ecma_ast::{
    ArrayLit, ArrowExpr, AssignExpr, AssignOp, BinExpr, BinaryOp, BlockStmt, BlockStmtOrExpr,
    CallExpr, Callee, CondExpr, Expr, ExprOrSpread, Ident, IdentName, Lit, MemberExpr, MemberProp, Number,
    ObjectLit, ParenExpr, Pat, PropOrSpread, ReturnStmt, Stmt, Str, UnaryExpr,
    UnaryOp,
};

use super::Codegen;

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

        // Handle Rust-to-TypeScript method mappings
        match method_name {
            // Iterator methods that are pass-through
            "iter" | "into_iter" | "collect" => receiver_expr,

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

            "to_string" => receiver_expr, // Strings are already strings in TS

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
        // Create an IIFE that implements the match as if-else chain
        // (() => { const __match = expr; const { a, b } = __match; if (guard) return ...; ... })()

        let scrutinee_expr = self.compile_expr(scrutinee);

        let temp_var = Ident::new("__match".into(), DUMMY_SP, SyntaxContext::empty());

        // Build the statements
        let mut stmts: Vec<Stmt> = vec![
            // const __match = scrutinee;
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

        // Process each arm - wrap each in an if(true) block for its own scope
        for arm in arms {
            // Build the statements for this arm
            let mut arm_stmts: Vec<Stmt> = vec![];

            // Extract pattern bindings - destructure from __match
            if self.pattern_has_bindings(&arm.pattern) {
                let pattern = self.compile_pattern(&arm.pattern);
                arm_stmts.push(Stmt::Decl(swc_ecma_ast::Decl::Var(Box::new(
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

            // Compile the body
            let body_expr = self.compile_expr(&arm.body);

            // If there's a guard, wrap in an if statement with its own scope
            if let Some(guard) = &arm.guard {
                let guard_expr = self.compile_expr(guard);
                arm_stmts.push(Stmt::If(swc_ecma_ast::IfStmt {
                    span: DUMMY_SP,
                    test: Box::new(guard_expr),
                    cons: Box::new(Stmt::Return(ReturnStmt {
                        span: DUMMY_SP,
                        arg: Some(Box::new(body_expr)),
                    })),
                    alt: None,
                }));
                // Wrap the arm statements in a block for its own scope
                stmts.push(Stmt::Block(BlockStmt {
                    span: DUMMY_SP,
                    stmts: arm_stmts,
                    ctxt: SyntaxContext::empty(),
                }));
            } else {
                // No guard - just return the body directly with destructuring
                arm_stmts.push(Stmt::Return(ReturnStmt {
                    span: DUMMY_SP,
                    arg: Some(Box::new(body_expr)),
                }));
                // Add the final arm and stop processing
                stmts.push(Stmt::Block(BlockStmt {
                    span: DUMMY_SP,
                    stmts: arm_stmts,
                    ctxt: SyntaxContext::empty(),
                }));
                break; // No need to process more arms after an unconditional return
            }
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
    }

    /// Check if a pattern has any variable bindings that need to be extracted
    fn pattern_has_bindings(&self, pattern: &crate::semantic::ResolvedPattern<'id>) -> bool {
        use crate::semantic::ResolvedPattern;
        match pattern {
            ResolvedPattern::Identifier { .. } => true,
            ResolvedPattern::Tuple(patterns) => patterns.iter().any(|p| self.pattern_has_bindings(p)),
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
        // Compile each parameter pattern into a Pat
        let compiled_params: Vec<Pat> = params
            .iter()
            .map(|p| self.compile_pattern(p))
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
