use super::TsCodegen;
use crate::codegen::Codegen;
use crate::codegen::shared::ShimType;
use crate::semantic::{ResolvedExpression, ResolvedMatchArm, ResolvedPattern};
use convert_case::{Case, Casing};
use std::collections::HashSet;
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    ArrowExpr, BlockStmt, BlockStmtOrExpr, CallExpr, Callee, Expr, ExprOrSpread, Ident, IdentName,
    KeyValueProp, Lit, ObjectLit, ParenExpr, Pat, Prop, PropName, PropOrSpread, ReturnStmt, Stmt,
    Str,
};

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

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_match_expr(
        &self,
        scrutinee: &ResolvedExpression,
        arms: &[ResolvedMatchArm],
    ) -> Expr {
        // Determine match type and compile appropriately
        let match_kind = self.determine_match_kind(arms);

        // Use hybrid strategy: utility for complex patterns, inline for simple ones
        match match_kind {
            // Simple patterns: inline switch is optimal
            MatchKind::SimpleEnum => self.compile_match_as_switch_simple(scrutinee, arms),
            MatchKind::Literal => self.compile_match_as_switch_literal(scrutinee, arms),

            // Complex enums and Result: use match() utility for cleaner output
            MatchKind::ComplexEnum | MatchKind::Result => {
                if self.should_use_match_utility(arms) {
                    self.compile_match_as_utility_call(scrutinee, arms)
                } else {
                    self.compile_match_as_if_chain(scrutinee, arms)
                }
            }

            // Option uses T | null representation, needs if-else chain
            MatchKind::Option => self.compile_match_as_if_chain(scrutinee, arms),

            // Fallback: if-chain for patterns with guards or complex conditions
            MatchKind::Other => self.compile_match_as_if_chain(scrutinee, arms),
        }
    }

    /// Determine what kind of match this is for optimal code generation
    fn determine_match_kind(&self, arms: &[ResolvedMatchArm]) -> MatchKind {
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
    fn is_simple_enum_match(&self, arms: &[ResolvedMatchArm]) -> bool {
        arms.iter().all(|arm| {
            matches!(
                &arm.pattern,
                ResolvedPattern::EnumVariant {
                    variant_pattern: crate::semantic::EnumVariantPattern::Unit,
                    ..
                } | ResolvedPattern::Wildcard
                    | ResolvedPattern::Identifier { .. }
            )
        })
    }

    fn should_use_match_utility(&self, arms: &[ResolvedMatchArm]) -> bool {
        !arms
            .iter()
            .any(|arm| arm.guard.is_some() || !self.pattern_is_destructure_only(&arm.pattern))
    }

    fn pattern_is_destructure_only(&self, pattern: &ResolvedPattern) -> bool {
        use crate::semantic::{EnumVariantPattern, ResolvedPattern};

        match pattern {
            ResolvedPattern::Wildcard | ResolvedPattern::Identifier { .. } => true,
            ResolvedPattern::Tuple(patterns) => patterns
                .iter()
                .all(|pattern| self.pattern_is_destructure_only(pattern)),
            ResolvedPattern::TupleStruct { patterns, .. } => patterns
                .iter()
                .all(|pattern| self.pattern_is_destructure_only(pattern)),
            ResolvedPattern::Struct { fields, .. } => fields
                .iter()
                .all(|(_, pattern)| self.pattern_is_destructure_only(pattern)),
            ResolvedPattern::EnumVariant {
                variant_pattern, ..
            } => match variant_pattern {
                EnumVariantPattern::Unit => true,
                EnumVariantPattern::Tuple(patterns) => patterns
                    .iter()
                    .all(|pattern| self.pattern_is_destructure_only(pattern)),
                EnumVariantPattern::Struct(fields) => fields
                    .iter()
                    .all(|(_, pattern)| self.pattern_is_destructure_only(pattern)),
            },
            ResolvedPattern::At { .. }
            | ResolvedPattern::Literal(_)
            | ResolvedPattern::Or(_)
            | ResolvedPattern::Range { .. }
            | ResolvedPattern::Slice { .. } => false,
        }
    }

    /// Compile match as switch statement for simple enums (unit variants only)
    /// switch (value) { case "Variant1": ...; case "Variant2": ...; }
    fn compile_match_as_switch_simple(
        &self,
        scrutinee: &ResolvedExpression,
        arms: &[ResolvedMatchArm],
    ) -> Expr {
        let scrutinee_expr = self.compile_expr(scrutinee);
        let mut cases: Vec<swc_core::ecma::ast::SwitchCase> = vec![];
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

    /// Compile match as switch for literal values
    fn compile_match_as_switch_literal(
        &self,
        scrutinee: &ResolvedExpression,
        arms: &[ResolvedMatchArm],
    ) -> Expr {
        let scrutinee_expr = self.compile_expr(scrutinee);
        let mut cases: Vec<swc_core::ecma::ast::SwitchCase> = vec![];
        let mut default_stmts: Option<Vec<Stmt>> = None;

        for arm in arms {
            let body_expr = self.compile_expr(&arm.body);
            let body_stmts = vec![Stmt::Return(ReturnStmt {
                span: DUMMY_SP,
                arg: Some(Box::new(body_expr)),
            })];

            match &arm.pattern {
                ResolvedPattern::Literal(lit) => {
                    let lit_expr = self.compile_literal(lit, None);
                    cases.push(self.make_switch_case(Some(Box::new(lit_expr)), body_stmts));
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
        scrutinee: &ResolvedExpression,
        arms: &[ResolvedMatchArm],
    ) -> Expr {
        let scrutinee_expr = self.compile_expr(scrutinee);
        let temp_var = Ident::new("__match".into(), DUMMY_SP, SyntaxContext::empty());

        let mut stmts: Vec<Stmt> = vec![Stmt::Decl(swc_core::ecma::ast::Decl::Var(Box::new(
            swc_core::ecma::ast::VarDecl {
                span: DUMMY_SP,
                kind: swc_core::ecma::ast::VarDeclKind::Const,
                declare: false,
                decls: vec![swc_core::ecma::ast::VarDeclarator {
                    span: DUMMY_SP,
                    name: Pat::Ident(swc_core::ecma::ast::BindingIdent {
                        id: temp_var.clone(),
                        type_ann: None,
                    }),
                    init: Some(Box::new(scrutinee_expr)),
                    definite: false,
                }],
                ctxt: SyntaxContext::empty(),
            },
        )))];

        for arm in arms {
            let pattern_condition = self.compile_pattern_condition(&arm.pattern, &temp_var);
            let mut body_stmts: Vec<Stmt> = vec![];

            if Self::pattern_has_bindings(&arm.pattern) {
                if let ResolvedPattern::Slice {
                    front,
                    middle: _,
                    back,
                } = &arm.pattern
                {
                    if !back.is_empty() {
                        self.compile_slice_pattern_bindings(
                            &mut body_stmts,
                            front,
                            back,
                            &temp_var,
                        );
                    } else {
                        self.append_pattern_binding(&mut body_stmts, &arm.pattern, &temp_var);
                    }
                } else {
                    self.append_pattern_binding(&mut body_stmts, &arm.pattern, &temp_var);
                }
            }

            let body_expr = self.compile_expr(&arm.body);
            self.finish_arm_body(&mut body_stmts, arm.guard.as_deref(), body_expr);

            if let Some(condition) = pattern_condition {
                stmts.push(Stmt::If(swc_core::ecma::ast::IfStmt {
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
                stmts.extend(body_stmts);
                if arm.guard.is_none() {
                    break;
                }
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

    fn append_pattern_binding(
        &self,
        stmts: &mut Vec<Stmt>,
        pattern: &ResolvedPattern,
        temp_var: &Ident,
    ) {
        let compiled_pattern = self.compile_pattern(pattern);
        stmts.push(Stmt::Decl(swc_core::ecma::ast::Decl::Var(Box::new(
            swc_core::ecma::ast::VarDecl {
                span: DUMMY_SP,
                kind: swc_core::ecma::ast::VarDeclKind::Const,
                declare: false,
                decls: vec![swc_core::ecma::ast::VarDeclarator {
                    span: DUMMY_SP,
                    name: compiled_pattern,
                    init: Some(Box::new(self.binding_source_expr(pattern, temp_var))),
                    definite: false,
                }],
                ctxt: SyntaxContext::empty(),
            },
        ))));
    }

    fn binding_source_expr(&self, pattern: &ResolvedPattern, temp_var: &Ident) -> Expr {
        use crate::semantic::EnumVariantPattern;

        match pattern {
            ResolvedPattern::EnumVariant {
                enum_name,
                variant_name,
                variant_pattern: EnumVariantPattern::Tuple(patterns),
            } if enum_name == "Option" && variant_name == "Some" && patterns.len() == 1 => {
                Expr::Ident(temp_var.clone())
            }
            ResolvedPattern::EnumVariant {
                enum_name,
                variant_name,
                variant_pattern: EnumVariantPattern::Tuple(patterns),
            } if enum_name == "Result" && variant_name == "Ok" && patterns.len() == 1 => {
                Expr::Member(swc_core::ecma::ast::MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(Expr::Ident(temp_var.clone())),
                    prop: swc_core::ecma::ast::MemberProp::Ident(IdentName::new(
                        "value".into(),
                        DUMMY_SP,
                    )),
                })
            }
            ResolvedPattern::EnumVariant {
                enum_name,
                variant_name,
                variant_pattern: EnumVariantPattern::Tuple(patterns),
            } if enum_name == "Result" && variant_name == "Err" && patterns.len() == 1 => {
                Expr::Member(swc_core::ecma::ast::MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(Expr::Ident(temp_var.clone())),
                    prop: swc_core::ecma::ast::MemberProp::Ident(IdentName::new(
                        "error".into(),
                        DUMMY_SP,
                    )),
                })
            }
            _ => Expr::Ident(temp_var.clone()),
        }
    }

    fn finish_arm_body(
        &self,
        body_stmts: &mut Vec<Stmt>,
        guard: Option<&ResolvedExpression>,
        body_expr: Expr,
    ) {
        let return_stmt = Stmt::Return(ReturnStmt {
            span: DUMMY_SP,
            arg: Some(Box::new(body_expr)),
        });

        if let Some(guard) = guard {
            body_stmts.push(Stmt::If(swc_core::ecma::ast::IfStmt {
                span: DUMMY_SP,
                test: Box::new(self.compile_expr(guard)),
                cons: Box::new(Stmt::Block(BlockStmt {
                    span: DUMMY_SP,
                    stmts: vec![return_stmt],
                    ctxt: SyntaxContext::empty(),
                })),
                alt: None,
            }));
        } else {
            body_stmts.push(return_stmt);
        }
    }

    /// Create a SwitchCase with statements wrapped in a block.
    /// This is required by JavaScript/TypeScript when case bodies contain variable declarations.
    fn make_switch_case(
        &self,
        test: Option<Box<Expr>>,
        stmts: Vec<Stmt>,
    ) -> swc_core::ecma::ast::SwitchCase {
        swc_core::ecma::ast::SwitchCase {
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
    fn wrap_switch_in_iife(
        &self,
        discriminant: Expr,
        cases: Vec<swc_core::ecma::ast::SwitchCase>,
    ) -> Expr {
        let switch_stmt = Stmt::Switch(swc_core::ecma::ast::SwitchStmt {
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

    // =========================================================================
    // match() Utility-based Code Generation
    // =========================================================================

    /// Compile match as a call to the match() utility function.
    /// Generates: match(scrutinee, { Variant1: (v) => ..., Variant2: ({ x, y }) => ... })
    fn compile_match_as_utility_call(
        &self,
        scrutinee: &ResolvedExpression,
        arms: &[ResolvedMatchArm],
    ) -> Expr {
        // Mark match utility as used
        self.shim_tracker.mark_used(ShimType::Match);

        let scrutinee_expr = self.compile_expr(scrutinee);

        // Build handlers object: { Variant1: () => ..., Variant2: ({ x }) => ..., _: () => ... }
        let handlers = self.build_match_handlers(arms);

        // Generate: match(scrutinee, handlers)
        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Ident(Ident::new(
                "match".into(),
                DUMMY_SP,
                SyntaxContext::empty(),
            )))),
            args: vec![
                ExprOrSpread {
                    spread: None,
                    expr: Box::new(scrutinee_expr),
                },
                ExprOrSpread {
                    spread: None,
                    expr: Box::new(handlers),
                },
            ],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    /// Build the handlers object for match() utility
    /// { Variant1: () => expr1, Variant2: ({ x, y }) => expr2, _: () => defaultExpr }
    fn build_match_handlers(&self, arms: &[ResolvedMatchArm]) -> Expr {
        let mut props: Vec<PropOrSpread> = vec![];
        let mut processed_variants: HashSet<String> = HashSet::new();

        for arm in arms {
            let (handler_name, handler_fn) = match &arm.pattern {
                ResolvedPattern::EnumVariant {
                    variant_name,
                    variant_pattern,
                    ..
                } => {
                    // Skip duplicate variants (first match wins)
                    if processed_variants.contains(variant_name) {
                        continue;
                    }
                    processed_variants.insert(variant_name.clone());

                    let handler = self.build_variant_handler(
                        variant_pattern,
                        &arm.body,
                        arm.guard.as_deref(),
                    );
                    (variant_name.clone(), handler)
                }
                ResolvedPattern::Wildcard | ResolvedPattern::Identifier { .. } => {
                    // Wildcard becomes the "_" handler
                    let handler = self.build_simple_handler(&arm.body);
                    ("_".to_string(), handler)
                }
                ResolvedPattern::Literal(lit) => {
                    // Literal pattern - use the literal value as the key
                    let key = self.literal_to_string(lit);
                    let handler = self.build_simple_handler(&arm.body);
                    (key, handler)
                }
                _ => continue,
            };

            props.push(PropOrSpread::Prop(Box::new(Prop::KeyValue(KeyValueProp {
                key: PropName::Ident(IdentName::new(handler_name.into(), DUMMY_SP)),
                value: Box::new(handler_fn),
            }))));
        }

        Expr::Object(ObjectLit {
            span: DUMMY_SP,
            props,
        })
    }

    /// Build a handler function for a variant pattern
    /// For unit variants: () => expr
    /// For tuple variants: ({ 0: a, 1: b }) => expr (destructures positionally)
    /// For struct variants: ({ x, y }) => expr
    fn build_variant_handler(
        &self,
        variant_pattern: &crate::semantic::EnumVariantPattern,
        body: &ResolvedExpression,
        guard: Option<&ResolvedExpression>,
    ) -> Expr {
        use crate::semantic::EnumVariantPattern;

        let body_expr = self.compile_expr(body);

        // If there's a guard, wrap the body in a conditional
        let final_body = if let Some(_guard_expr) = guard {
            // Guards are better handled with matchWithGuards()
            // For now, just use the body directly
            body_expr
        } else {
            body_expr
        };

        match variant_pattern {
            EnumVariantPattern::Unit => {
                // () => body
                self.make_arrow_fn(vec![], final_body)
            }
            EnumVariantPattern::Tuple(patterns) => {
                // ({ 0: a, 1: b }) => body
                if patterns.is_empty() {
                    self.make_arrow_fn(vec![], final_body)
                } else {
                    let pattern = self.build_tuple_destructure_pattern_from_patterns(patterns);
                    self.make_arrow_fn_with_pattern(pattern, final_body)
                }
            }
            EnumVariantPattern::Struct(fields) => {
                // ({ x, y }) => body
                if fields.is_empty() {
                    self.make_arrow_fn(vec![], final_body)
                } else {
                    let pattern = self.build_struct_destructure_pattern_from_fields(fields);
                    self.make_arrow_fn_with_pattern(pattern, final_body)
                }
            }
        }
    }

    /// Build a simple handler function: () => expr
    fn build_simple_handler(&self, body: &ResolvedExpression) -> Expr {
        let body_expr = self.compile_expr(body);
        self.make_arrow_fn(vec![], body_expr)
    }

    /// Create an arrow function: () => expr
    fn make_arrow_fn(&self, params: Vec<Pat>, body: Expr) -> Expr {
        Expr::Arrow(ArrowExpr {
            span: DUMMY_SP,
            params,
            body: Box::new(BlockStmtOrExpr::Expr(Box::new(body))),
            is_async: false,
            is_generator: false,
            type_params: None,
            return_type: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    /// Create an arrow function with a destructuring pattern parameter
    fn make_arrow_fn_with_pattern(&self, pattern: Pat, body: Expr) -> Expr {
        Expr::Arrow(ArrowExpr {
            span: DUMMY_SP,
            params: vec![pattern],
            body: Box::new(BlockStmtOrExpr::Expr(Box::new(body))),
            is_async: false,
            is_generator: false,
            type_params: None,
            return_type: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    /// Build object destructuring pattern for tuple: { 0: a, 1: b }
    fn build_tuple_destructure_pattern_from_patterns(&self, patterns: &[ResolvedPattern]) -> Pat {
        use swc_core::ecma::ast::{KeyValuePatProp, ObjectPat, ObjectPatProp};

        let props: Vec<ObjectPatProp> = patterns
            .iter()
            .enumerate()
            .map(|(idx, pattern)| {
                ObjectPatProp::KeyValue(KeyValuePatProp {
                    key: PropName::Num(swc_core::ecma::ast::Number {
                        span: DUMMY_SP,
                        value: idx as f64,
                        raw: None,
                    }),
                    value: Box::new(self.compile_pattern(pattern)),
                })
            })
            .collect();

        Pat::Object(ObjectPat {
            span: DUMMY_SP,
            props,
            optional: false,
            type_ann: None,
        })
    }

    /// Build object destructuring pattern for struct: { x, y }
    fn build_struct_destructure_pattern_from_fields(
        &self,
        fields: &[(String, ResolvedPattern)],
    ) -> Pat {
        use swc_core::ecma::ast::{
            AssignPatProp, BindingIdent, KeyValuePatProp, ObjectPat, ObjectPatProp,
        };

        let props: Vec<ObjectPatProp> = fields
            .iter()
            .map(|(field_name, pattern)| {
                let ts_field_name = field_name.to_case(Case::Camel);

                if let ResolvedPattern::Identifier { name, .. } = pattern {
                    let binding_name = name.to_case(Case::Camel);
                    if binding_name == ts_field_name {
                        return ObjectPatProp::Assign(AssignPatProp {
                            span: DUMMY_SP,
                            key: BindingIdent {
                                id: Ident::new(
                                    binding_name.into(),
                                    DUMMY_SP,
                                    SyntaxContext::empty(),
                                ),
                                type_ann: None,
                            },
                            value: None,
                        });
                    }
                }

                ObjectPatProp::KeyValue(KeyValuePatProp {
                    key: PropName::Ident(IdentName::new(ts_field_name.into(), DUMMY_SP)),
                    value: Box::new(self.compile_pattern(pattern)),
                })
            })
            .collect();

        Pat::Object(ObjectPat {
            span: DUMMY_SP,
            props,
            optional: false,
            type_ann: None,
        })
    }

    /// Convert a literal to its string representation for use as object key
    fn literal_to_string(&self, lit: &crate::semantic::ResolvedLiteral) -> String {
        use crate::semantic::ResolvedLiteral;
        match lit {
            ResolvedLiteral::Number(s) => s.clone(),
            ResolvedLiteral::BigInt(s) => s.clone(),
            ResolvedLiteral::String(s) => s.clone(),
            ResolvedLiteral::Char(c) => c.to_string(),
            ResolvedLiteral::Bool(b) => b.to_string(),
            ResolvedLiteral::Unit => "undefined".to_string(),
            ResolvedLiteral::Null => "null".to_string(),
        }
    }
}
