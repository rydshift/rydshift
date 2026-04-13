//! Statement code generation - translates ResolvedStatement to SWC Stmt

use crate::codegen::Codegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{ResolvedType, SymbolInfo};
use crate::semantic::{
    ResolvedBlock, ResolvedExpression, ResolvedExpressionKind, ResolvedItem, ResolvedPattern,
    ResolvedStatement,
};
use convert_case::{Case, Casing};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    CallExpr, Callee, Decl, Expr, ExprStmt, FnDecl, Function, Ident, IdentName, Lit, MemberExpr,
    MemberProp, ObjectLit, Param, Pat, PropOrSpread, ReturnStmt, Stmt, TsConstAssertion, TsTypeAnn,
    TsTypeParam, TsTypeParamDecl, UnaryExpr, UnaryOp, VarDecl, VarDeclKind, VarDeclarator,
};

use super::TsCodegen;

impl<'a> TsCodegen<'a> {
    /// Compile a resolved statement into an SWC statement
    pub(crate) fn compile_stmt(&self, stmt: &ResolvedStatement) -> Vec<Stmt> {
        match stmt {
            ResolvedStatement::Let {
                pattern,
                initializer,
                ..
            } => self.compile_let_stmt(pattern, initializer.as_deref()),
            ResolvedStatement::Expression(expr) => {
                // Check if this is a return expression - needs special handling
                if let ResolvedExpressionKind::Return(inner) = &expr.kind {
                    vec![Stmt::Return(ReturnStmt {
                        span: DUMMY_SP,
                        arg: inner.as_ref().map(|e| Box::new(self.compile_expr(e))),
                    })]
                // Check if this is an if expression with early returns - compile as statement
                } else if let ResolvedExpressionKind::If {
                    condition,
                    then_block,
                    else_block,
                } = &expr.kind
                {
                    self.compile_if_stmt(condition, then_block, else_block.as_ref())
                } else {
                    vec![Stmt::Expr(ExprStmt {
                        span: DUMMY_SP,
                        expr: Box::new(self.compile_expr(expr)),
                    })]
                }
            }
            ResolvedStatement::Item(item) => {
                // Compile local items (e.g., local functions) as statements
                self.compile_local_item(item)
            }
        }
    }

    /// Compile a local item (e.g., local function) as a statement
    fn compile_local_item(&self, item: &ResolvedItem) -> Vec<Stmt> {
        match item {
            ResolvedItem::Function { id, body } => {
                if let Some(SymbolInfo::Function {
                    name,
                    signature,
                    generics,
                    param_patterns,
                    ..
                }) = self.module.symbol_table.get(*id)
                {
                    let func_name = name.to_case(Case::Camel);
                    let ident = Ident::new(func_name.into(), DUMMY_SP, SyntaxContext::empty());

                    let type_compiler =
                        TypeCompiler::with_generics_and_shim_tracker(generics, self.shim_tracker());

                    // Generate type parameters
                    let type_params = {
                        let params: Vec<TsTypeParam> = generics
                            .iter()
                            .filter(|g| !TypeCompiler::has_arithmetic_bounds(&g.bounds))
                            .map(|g| TsTypeParam {
                                span: DUMMY_SP,
                                name: Ident::new(
                                    g.name.clone().into(),
                                    DUMMY_SP,
                                    SyntaxContext::empty(),
                                ),
                                is_in: false,
                                is_out: false,
                                is_const: false,
                                constraint: type_compiler.compile_trait_bounds(&g.bounds),
                                default: None,
                            })
                            .collect();
                        if params.is_empty() {
                            None
                        } else {
                            Some(Box::new(TsTypeParamDecl {
                                span: DUMMY_SP,
                                params,
                            }))
                        }
                    };

                    // Generate parameters
                    let params: Vec<Param> = signature
                        .param_names
                        .iter()
                        .zip(signature.param_types.iter())
                        .map(|(param_name, param_type)| {
                            let ts_name = if param_name.starts_with('_') {
                                param_name.clone()
                            } else {
                                param_name.to_case(Case::Camel)
                            };
                            Param {
                                span: DUMMY_SP,
                                decorators: Vec::new(),
                                pat: Pat::Ident(swc_core::ecma::ast::BindingIdent {
                                    id: Ident::new(
                                        ts_name.into(),
                                        DUMMY_SP,
                                        SyntaxContext::empty(),
                                    ),
                                    type_ann: Some(Box::new(TsTypeAnn {
                                        span: DUMMY_SP,
                                        type_ann: Box::new(type_compiler.compile(param_type)),
                                    })),
                                }),
                            }
                        })
                        .collect();

                    let return_type = Some(Box::new(TsTypeAnn {
                        span: DUMMY_SP,
                        type_ann: Box::new(type_compiler.compile(&signature.return_type)),
                    }));

                    // Generate function body with destructuring statements prepended
                    let mut body_block = self.compile_block(body);

                    // Generate destructuring statements for parameters with patterns
                    let destructuring_stmts = self
                        .generate_destructuring_statements(&signature.param_names, param_patterns);

                    if !destructuring_stmts.is_empty() {
                        let mut new_stmts = destructuring_stmts;
                        new_stmts.extend(body_block.stmts);
                        body_block.stmts = new_stmts;
                    }

                    let function = Function {
                        params,
                        decorators: Vec::new(),
                        span: DUMMY_SP,
                        body: Some(body_block),
                        is_generator: false,
                        is_async: false,
                        type_params,
                        return_type,
                        ctxt: SyntaxContext::empty(),
                    };

                    let decl = Decl::Fn(FnDecl {
                        ident,
                        declare: false,
                        function: Box::new(function),
                    });

                    vec![Stmt::Decl(decl)]
                } else {
                    vec![]
                }
            }
            // Other items (structs, enums, etc.) are typically not defined inside blocks
            // in normal Rust code, but if they are, we ignore them for now
            _ => vec![],
        }
    }

    fn compile_let_stmt(
        &self,
        pattern: &crate::semantic::ResolvedPattern,
        initializer: Option<&crate::semantic::ResolvedExpression>,
    ) -> Vec<Stmt> {
        // Skip compile-time-only declarations (e.g., `let _: AssertParamIsClone<T>;`)
        // These have no initializer and use wildcard patterns - they're type assertions only
        if initializer.is_none() {
            match pattern {
                ResolvedPattern::Wildcard => {
                    // Pure wildcard `_` with no initializer - skip entirely
                    return vec![];
                }
                ResolvedPattern::Identifier { name, .. } if name.starts_with('_') => {
                    // Named wildcard like `_0` with no initializer - skip entirely
                    return vec![];
                }
                _ => {}
            }
        }

        // Check if initializer is a Try (?) expression - needs special handling
        if let Some(init_expr) = initializer
            && let ResolvedExpressionKind::Try(inner) = &init_expr.kind
        {
            return self.compile_let_with_try(pattern, inner);
        }

        let pat = self.compile_pattern(pattern);

        // Get the variable's declared type from the symbol table (from type annotation)
        let declared_type = self.get_variable_type_from_pattern(pattern);

        // For collection constructors (HashSet::new, HashMap::new, etc.), use the variable's
        // inferred type from the symbol table instead of the expression's type.
        // This allows type inference from .insert() calls to propagate.
        let init = initializer.map(|e| {
            if let ResolvedExpressionKind::StdTypeConstructor {
                type_name,
                method_name,
                args,
            } = &e.kind
            {
                Box::new(self.compile_std_type_constructor(
                    type_name,
                    method_name,
                    args,
                    &declared_type,
                ))
            } else if let ResolvedExpressionKind::MethodCall {
                receiver,
                method_name,
                ..
            } = &e.kind
            {
                // Handle .collect() on range expressions - pass the declared type for BigInt handling
                if method_name == "collect"
                    && let ResolvedExpressionKind::Range {
                        start,
                        end,
                        inclusive,
                    } = &receiver.kind
                {
                    // Compile range with the declared type (e.g., Vec<bigint>)
                    return Box::new(self.compile_range_expr(
                        start.as_deref(),
                        end.as_deref(),
                        *inclusive,
                        &declared_type,
                    ));
                }
                Box::new(self.compile_expr(e))
            } else {
                Box::new(self.compile_expr(e))
            }
        });

        // Use `const` for immutable bindings, `let` for mutable
        // Rust: `let x` -> TS: `const x`
        // Rust: `let mut x` -> TS: `let x`
        let kind = if Self::is_pattern_mutable(pattern) {
            VarDeclKind::Let
        } else {
            VarDeclKind::Const
        };

        vec![Stmt::Decl(Decl::Var(Box::new(VarDecl {
            span: DUMMY_SP,
            kind,
            declare: false,
            decls: vec![VarDeclarator {
                span: DUMMY_SP,
                name: pat,
                init,
                definite: false,
            }],
            ctxt: SyntaxContext::empty(),
        })))]
    }

    /// Get the variable's type from the symbol table based on the pattern.
    /// This is used to get the inferred type for collection constructors.
    fn get_variable_type_from_pattern(&self, pattern: &ResolvedPattern) -> ResolvedType {
        if let ResolvedPattern::Identifier { id, .. } = pattern
            && let Some(SymbolInfo::Variable { ty, .. }) = self.module.symbol_table.get(*id)
        {
            return ty.clone();
        }
        ResolvedType::Unknown
    }

    /// Compile `let x = expr?;` with special handling for map_err patterns.
    ///
    /// For `let n = s.parse().map_err(|_| Error)?;` generates:
    /// ```typescript
    /// const n = Number(s);
    /// if (Number.isNaN(n)) {
    ///     return { ok: false, error: { tag: "Error" } } as const;
    /// }
    /// ```
    fn compile_let_with_try(
        &self,
        pattern: &crate::semantic::ResolvedPattern,
        inner_expr: &ResolvedExpression,
    ) -> Vec<Stmt> {
        // Check for map_err pattern: expr.map_err(closure)?
        if let ResolvedExpressionKind::MethodCall {
            receiver,
            method_name,
            args,
            ..
        } = &inner_expr.kind
            && method_name == "map_err"
            && args.len() == 1
        {
            return self.compile_try_with_map_err(pattern, receiver, &args[0]);
        }

        // Default: simple try pattern without map_err
        self.compile_simple_try(pattern, inner_expr)
    }

    /// Compile `let x = base_expr.map_err(closure)?`
    /// Generates flattened if-return code
    fn compile_try_with_map_err(
        &self,
        pattern: &crate::semantic::ResolvedPattern,
        base_expr: &ResolvedExpression,
        error_closure: &ResolvedExpression,
    ) -> Vec<Stmt> {
        // Extract the closure body (the mapped error expression)
        let mapped_error = if let ResolvedExpressionKind::Closure { body, .. } = &error_closure.kind
        {
            self.compile_expr(body)
        } else {
            // Fallback: just compile the expression directly
            self.compile_expr(error_closure)
        };

        // Check if base_expr is str.parse() - needs special handling
        if let ResolvedExpressionKind::MethodCall {
            receiver,
            method_name,
            ..
        } = &base_expr.kind
            && method_name == "parse"
        {
            return self.compile_parse_with_error(pattern, receiver, mapped_error);
        }

        // Default: compile as Result check with mapped error
        self.compile_result_try_with_mapped_error(pattern, base_expr, mapped_error)
    }

    /// Compile `let n = s.parse().map_err(closure)?` for string parsing
    /// Generates: const n = Number(s); if (Number.isNaN(n)) { return error; }
    fn compile_parse_with_error(
        &self,
        pattern: &crate::semantic::ResolvedPattern,
        string_expr: &ResolvedExpression,
        mapped_error: Expr,
    ) -> Vec<Stmt> {
        let compiled_string = self.compile_expr(string_expr);
        let pat = self.compile_pattern(pattern);
        let kind = if Self::is_pattern_mutable(pattern) {
            VarDeclKind::Let
        } else {
            VarDeclKind::Const
        };

        // const n = Number(s);
        let var_decl = Stmt::Decl(Decl::Var(Box::new(VarDecl {
            span: DUMMY_SP,
            kind,
            declare: false,
            decls: vec![VarDeclarator {
                span: DUMMY_SP,
                name: pat.clone(),
                init: Some(Box::new(Expr::Call(CallExpr {
                    span: DUMMY_SP,
                    callee: Callee::Expr(Box::new(Expr::Ident(Ident::new(
                        "Number".into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    )))),
                    args: vec![swc_core::ecma::ast::ExprOrSpread {
                        spread: None,
                        expr: Box::new(compiled_string),
                    }],
                    type_args: None,
                    ctxt: SyntaxContext::empty(),
                }))),
                definite: false,
            }],
            ctxt: SyntaxContext::empty(),
        })));

        // Get the variable name for the isNaN check
        let var_ident = self.pattern_to_ident(pattern);

        // if (Number.isNaN(n)) { return { ok: false, error: mapped_error } as const; }
        let error_return = self.make_error_result(mapped_error);
        let check_stmt = Stmt::If(swc_core::ecma::ast::IfStmt {
            span: DUMMY_SP,
            test: Box::new(Expr::Call(CallExpr {
                span: DUMMY_SP,
                callee: Callee::Expr(Box::new(Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(Expr::Ident(Ident::new(
                        "Number".into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ))),
                    prop: MemberProp::Ident(IdentName::new("isNaN".into(), DUMMY_SP)),
                }))),
                args: vec![swc_core::ecma::ast::ExprOrSpread {
                    spread: None,
                    expr: Box::new(Expr::Ident(var_ident)),
                }],
                type_args: None,
                ctxt: SyntaxContext::empty(),
            })),
            cons: Box::new(Stmt::Return(ReturnStmt {
                span: DUMMY_SP,
                arg: Some(Box::new(error_return)),
            })),
            alt: None,
        });

        vec![var_decl, check_stmt]
    }

    /// Compile a generic Result try with mapped error
    fn compile_result_try_with_mapped_error(
        &self,
        pattern: &crate::semantic::ResolvedPattern,
        base_expr: &ResolvedExpression,
        mapped_error: Expr,
    ) -> Vec<Stmt> {
        let temp_var = Ident::new("__res".into(), DUMMY_SP, SyntaxContext::empty());
        let compiled_base = self.compile_expr(base_expr);

        // const __res = base_expr;
        let res_decl = Stmt::Decl(Decl::Var(Box::new(VarDecl {
            span: DUMMY_SP,
            kind: VarDeclKind::Const,
            declare: false,
            decls: vec![VarDeclarator {
                span: DUMMY_SP,
                name: Pat::Ident(swc_core::ecma::ast::BindingIdent {
                    id: temp_var.clone(),
                    type_ann: None,
                }),
                init: Some(Box::new(compiled_base)),
                definite: false,
            }],
            ctxt: SyntaxContext::empty(),
        })));

        // if (!__res.ok) { return { ok: false, error: mapped_error } as const; }
        let error_return = self.make_error_result(mapped_error);
        let check_stmt = Stmt::If(swc_core::ecma::ast::IfStmt {
            span: DUMMY_SP,
            test: Box::new(Expr::Unary(UnaryExpr {
                span: DUMMY_SP,
                op: UnaryOp::Bang,
                arg: Box::new(Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(Expr::Ident(temp_var.clone())),
                    prop: MemberProp::Ident(IdentName::new("ok".into(), DUMMY_SP)),
                })),
            })),
            cons: Box::new(Stmt::Return(ReturnStmt {
                span: DUMMY_SP,
                arg: Some(Box::new(error_return)),
            })),
            alt: None,
        });

        // const x = __res.value;
        let pat = self.compile_pattern(pattern);
        let kind = if Self::is_pattern_mutable(pattern) {
            VarDeclKind::Let
        } else {
            VarDeclKind::Const
        };

        let value_decl = Stmt::Decl(Decl::Var(Box::new(VarDecl {
            span: DUMMY_SP,
            kind,
            declare: false,
            decls: vec![VarDeclarator {
                span: DUMMY_SP,
                name: pat,
                init: Some(Box::new(Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(Expr::Ident(temp_var)),
                    prop: MemberProp::Ident(IdentName::new("value".into(), DUMMY_SP)),
                }))),
                definite: false,
            }],
            ctxt: SyntaxContext::empty(),
        })));

        vec![res_decl, check_stmt, value_decl]
    }

    /// Compile simple try without map_err
    fn compile_simple_try(
        &self,
        pattern: &crate::semantic::ResolvedPattern,
        inner_expr: &ResolvedExpression,
    ) -> Vec<Stmt> {
        let try_name = self.unique_try();
        let temp_var = Ident::new(try_name.into(), DUMMY_SP, SyntaxContext::empty());
        let compiled_inner = self.compile_expr(inner_expr);

        // const __tryN = expr;
        let try_decl = Stmt::Decl(Decl::Var(Box::new(VarDecl {
            span: DUMMY_SP,
            kind: VarDeclKind::Const,
            declare: false,
            decls: vec![VarDeclarator {
                span: DUMMY_SP,
                name: Pat::Ident(swc_core::ecma::ast::BindingIdent {
                    id: temp_var.clone(),
                    type_ann: None,
                }),
                init: Some(Box::new(compiled_inner)),
                definite: false,
            }],
            ctxt: SyntaxContext::empty(),
        })));

        // if (!__try.ok) return __try;
        let check_stmt = Stmt::If(swc_core::ecma::ast::IfStmt {
            span: DUMMY_SP,
            test: Box::new(Expr::Unary(UnaryExpr {
                span: DUMMY_SP,
                op: UnaryOp::Bang,
                arg: Box::new(Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(Expr::Ident(temp_var.clone())),
                    prop: MemberProp::Ident(IdentName::new("ok".into(), DUMMY_SP)),
                })),
            })),
            cons: Box::new(Stmt::Return(ReturnStmt {
                span: DUMMY_SP,
                arg: Some(Box::new(Expr::Ident(temp_var.clone()))),
            })),
            alt: None,
        });

        // const x = __try.value;
        let pat = self.compile_pattern(pattern);
        let kind = if Self::is_pattern_mutable(pattern) {
            VarDeclKind::Let
        } else {
            VarDeclKind::Const
        };

        let value_decl = Stmt::Decl(Decl::Var(Box::new(VarDecl {
            span: DUMMY_SP,
            kind,
            declare: false,
            decls: vec![VarDeclarator {
                span: DUMMY_SP,
                name: pat,
                init: Some(Box::new(Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(Expr::Ident(temp_var)),
                    prop: MemberProp::Ident(IdentName::new("value".into(), DUMMY_SP)),
                }))),
                definite: false,
            }],
            ctxt: SyntaxContext::empty(),
        })));

        vec![try_decl, check_stmt, value_decl]
    }

    /// Create { ok: false, error: expr } as const
    fn make_error_result(&self, error_expr: Expr) -> Expr {
        Expr::TsConstAssertion(TsConstAssertion {
            span: DUMMY_SP,
            expr: Box::new(Expr::Object(ObjectLit {
                span: DUMMY_SP,
                props: vec![
                    PropOrSpread::Prop(Box::new(swc_core::ecma::ast::Prop::KeyValue(
                        swc_core::ecma::ast::KeyValueProp {
                            key: swc_core::ecma::ast::PropName::Ident(IdentName::new(
                                "ok".into(),
                                DUMMY_SP,
                            )),
                            value: Box::new(Expr::Lit(Lit::Bool(swc_core::ecma::ast::Bool {
                                span: DUMMY_SP,
                                value: false,
                            }))),
                        },
                    ))),
                    PropOrSpread::Prop(Box::new(swc_core::ecma::ast::Prop::KeyValue(
                        swc_core::ecma::ast::KeyValueProp {
                            key: swc_core::ecma::ast::PropName::Ident(IdentName::new(
                                "error".into(),
                                DUMMY_SP,
                            )),
                            value: Box::new(error_expr),
                        },
                    ))),
                ],
            })),
        })
    }

    /// Create { ok: true, value: expr } as const
    pub(crate) fn make_ok_result(&self, value_expr: Expr) -> Expr {
        Expr::TsConstAssertion(TsConstAssertion {
            span: DUMMY_SP,
            expr: Box::new(Expr::Object(ObjectLit {
                span: DUMMY_SP,
                props: vec![
                    PropOrSpread::Prop(Box::new(swc_core::ecma::ast::Prop::KeyValue(
                        swc_core::ecma::ast::KeyValueProp {
                            key: swc_core::ecma::ast::PropName::Ident(IdentName::new(
                                "ok".into(),
                                DUMMY_SP,
                            )),
                            value: Box::new(Expr::Lit(Lit::Bool(swc_core::ecma::ast::Bool {
                                span: DUMMY_SP,
                                value: true,
                            }))),
                        },
                    ))),
                    PropOrSpread::Prop(Box::new(swc_core::ecma::ast::Prop::KeyValue(
                        swc_core::ecma::ast::KeyValueProp {
                            key: swc_core::ecma::ast::PropName::Ident(IdentName::new(
                                "value".into(),
                                DUMMY_SP,
                            )),
                            value: Box::new(value_expr),
                        },
                    ))),
                ],
            })),
        })
    }

    /// Extract identifier from pattern (for simple identifier patterns)
    fn pattern_to_ident(&self, pattern: &crate::semantic::ResolvedPattern) -> Ident {
        match pattern {
            crate::semantic::ResolvedPattern::Identifier { name, .. } => {
                Ident::new(name.clone().into(), DUMMY_SP, SyntaxContext::empty())
            }
            _ => Ident::new("__v".into(), DUMMY_SP, SyntaxContext::empty()),
        }
    }

    /// Check if a pattern contains any mutable bindings
    pub(crate) fn is_pattern_mutable(pattern: &crate::semantic::ResolvedPattern) -> bool {
        match pattern {
            crate::semantic::ResolvedPattern::Identifier { is_mut, .. } => *is_mut,
            crate::semantic::ResolvedPattern::Tuple(patterns) => {
                patterns.iter().any(Self::is_pattern_mutable)
            }
            crate::semantic::ResolvedPattern::Struct { fields, .. } => {
                fields.iter().any(|(_, p)| Self::is_pattern_mutable(p))
            }
            crate::semantic::ResolvedPattern::Or(patterns) => {
                patterns.iter().any(Self::is_pattern_mutable)
            }
            crate::semantic::ResolvedPattern::At { subpattern, .. } => {
                Self::is_pattern_mutable(subpattern)
            }
            _ => false,
        }
    }

    /// Compile an if expression as a statement (for early returns, etc.)
    fn compile_if_stmt(
        &self,
        condition: &crate::semantic::ResolvedExpression,
        then_block: &ResolvedBlock,
        else_block: Option<&ResolvedBlock>,
    ) -> Vec<Stmt> {
        if let ResolvedExpressionKind::Literal(crate::semantic::ResolvedLiteral::Bool(value)) =
            &condition.kind
        {
            return if *value {
                self.compile_block_stmts(then_block)
            } else if let Some(else_b) = else_block {
                self.compile_block_stmts(else_b)
            } else {
                vec![]
            };
        }

        let test = Box::new(self.compile_expr(condition));
        let cons_stmts = self.compile_block_stmts(then_block);
        let cons = Box::new(Stmt::Block(swc_core::ecma::ast::BlockStmt {
            span: DUMMY_SP,
            stmts: cons_stmts,
            ctxt: SyntaxContext::empty(),
        }));

        let alt = else_block.map(|else_b| {
            let alt_stmts = self.compile_block_stmts(else_b);
            Box::new(Stmt::Block(swc_core::ecma::ast::BlockStmt {
                span: DUMMY_SP,
                stmts: alt_stmts,
                ctxt: SyntaxContext::empty(),
            }))
        });

        vec![Stmt::If(swc_core::ecma::ast::IfStmt {
            span: DUMMY_SP,
            test,
            cons,
            alt,
        })]
    }

    /// Compile a block's statements into a vector of SWC statements
    pub(crate) fn compile_block_stmts(&self, block: &ResolvedBlock) -> Vec<Stmt> {
        let mut stmts: Vec<Stmt> = block
            .statements
            .iter()
            .flat_map(|stmt| self.compile_stmt(stmt))
            .collect();

        // Add the tail expression as a return statement
        if let Some(tail) = &block.tail_expression {
            if tail.resolved_type == ResolvedType::Unit {
                stmts.push(Stmt::Expr(ExprStmt {
                    span: DUMMY_SP,
                    expr: Box::new(self.compile_expr(tail)),
                }));
            } else {
                stmts.push(Stmt::Return(ReturnStmt {
                    span: DUMMY_SP,
                    arg: Some(Box::new(self.compile_expr(tail))),
                }));
            }
        }

        stmts
    }
}
