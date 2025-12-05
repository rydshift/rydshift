use super::JsCodegen;
use crate::semantic::{ResolvedExpression, ResolvedMatchArm, ResolvedPattern};
use std::collections::{HashMap, HashSet};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    ArrowExpr, BlockStmt, BlockStmtOrExpr, CallExpr, Callee, Expr, Ident, IdentName, Lit,
    MemberExpr, MemberProp, ParenExpr, Pat, ReturnStmt, Stmt, Str,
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

impl<'a, 'id> JsCodegen<'a, 'id> {
    pub(crate) fn compile_match_expr(
        &self,
        scrutinee: &ResolvedExpression<'id>,
        arms: &[ResolvedMatchArm<'id>],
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
    fn determine_match_kind(&self, arms: &[ResolvedMatchArm<'id>]) -> MatchKind {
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
    fn is_simple_enum_match(&self, arms: &[ResolvedMatchArm<'id>]) -> bool {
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

    /// Compile match as switch statement for simple enums (unit variants only)
    /// switch (value) { case "Variant1": ...; case "Variant2": ...; }
    fn compile_match_as_switch_simple(
        &self,
        scrutinee: &ResolvedExpression<'id>,
        arms: &[ResolvedMatchArm<'id>],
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

    /// Compile match as switch on .tag for complex enums
    /// switch (value.tag) { case "Variant1": { const {...} = value; ...; } }
    fn compile_match_as_switch_tag(
        &self,
        scrutinee: &ResolvedExpression<'id>,
        arms: &[ResolvedMatchArm<'id>],
    ) -> Expr {
        let scrutinee_expr = self.compile_expr(scrutinee);
        let temp_var = Ident::new("__match".into(), DUMMY_SP, SyntaxContext::empty());

        // Group arms by variant name
        let mut variant_arms: HashMap<String, Vec<&ResolvedMatchArm<'id>>> = HashMap::new();
        let mut wildcard_arm: Option<&ResolvedMatchArm<'id>> = None;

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

        let mut cases: Vec<swc_core::ecma::ast::SwitchCase> = vec![];

        // Process arms in original order to preserve match semantics
        let mut processed_variants: HashSet<String> = HashSet::new();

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
        arms: &[ResolvedMatchArm<'id>],
    ) -> Expr {
        let scrutinee_expr = self.compile_expr(scrutinee);
        let temp_var = Ident::new("__match".into(), DUMMY_SP, SyntaxContext::empty());

        let mut ok_arms: Vec<&ResolvedMatchArm<'id>> = vec![];
        let mut err_arms: Vec<&ResolvedMatchArm<'id>> = vec![];

        for arm in arms {
            if let ResolvedPattern::EnumVariant { variant_name, .. } = &arm.pattern {
                if variant_name == "Ok" {
                    ok_arms.push(arm);
                } else if variant_name == "Err" {
                    err_arms.push(arm);
                }
            }
        }

        let mut cases: Vec<swc_core::ecma::ast::SwitchCase> = vec![];

        // case true (Ok)
        if !ok_arms.is_empty() {
            let case_stmts = self.compile_variant_case_body(&ok_arms, &temp_var);
            cases.push(self.make_switch_case(
                Some(Box::new(Expr::Lit(Lit::Bool(swc_core::ecma::ast::Bool {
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
                Some(Box::new(Expr::Lit(Lit::Bool(swc_core::ecma::ast::Bool {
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
        arms: &[ResolvedMatchArm<'id>],
    ) -> Expr {
        // Option is represented as T | null, so we use if-else with null checks
        self.compile_match_as_if_chain(scrutinee, arms)
    }

    /// Compile match as switch for literal values
    fn compile_match_as_switch_literal(
        &self,
        scrutinee: &ResolvedExpression<'id>,
        arms: &[ResolvedMatchArm<'id>],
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
        scrutinee: &ResolvedExpression<'id>,
        arms: &[ResolvedMatchArm<'id>],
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
                        let pattern = self.compile_pattern(&arm.pattern);
                        body_stmts.push(Stmt::Decl(swc_core::ecma::ast::Decl::Var(Box::new(
                            swc_core::ecma::ast::VarDecl {
                                span: DUMMY_SP,
                                kind: swc_core::ecma::ast::VarDeclKind::Const,
                                declare: false,
                                decls: vec![swc_core::ecma::ast::VarDeclarator {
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
                    body_stmts.push(Stmt::Decl(swc_core::ecma::ast::Decl::Var(Box::new(
                        swc_core::ecma::ast::VarDecl {
                            span: DUMMY_SP,
                            kind: swc_core::ecma::ast::VarDeclKind::Const,
                            declare: false,
                            decls: vec![swc_core::ecma::ast::VarDeclarator {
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
                stmts.push(Stmt::If(swc_core::ecma::ast::IfStmt {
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
        arms: &[&ResolvedMatchArm<'id>],
        temp_var: &Ident,
    ) -> Vec<Stmt> {
        let mut stmts: Vec<Stmt> = vec![];

        // Add destructuring if any arm has bindings
        let first_arm_with_bindings = arms
            .iter()
            .find(|arm| Self::pattern_has_bindings(&arm.pattern));
        if let Some(arm) = first_arm_with_bindings {
            let pattern = self.compile_pattern(&arm.pattern);
            stmts.push(Stmt::Decl(swc_core::ecma::ast::Decl::Var(Box::new(
                swc_core::ecma::ast::VarDecl {
                    span: DUMMY_SP,
                    kind: swc_core::ecma::ast::VarDeclKind::Const,
                    declare: false,
                    decls: vec![swc_core::ecma::ast::VarDeclarator {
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
                stmts.push(Stmt::If(swc_core::ecma::ast::IfStmt {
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

    /// Wrap switch in IIFE with temp variable binding:
    /// (() => { const __match = expr; switch(__match.prop) { ... } })()
    fn wrap_switch_in_iife_with_binding(
        &self,
        scrutinee: Expr,
        temp_var: Ident,
        discriminant: Expr,
        cases: Vec<swc_core::ecma::ast::SwitchCase>,
    ) -> Expr {
        let var_decl = Stmt::Decl(swc_core::ecma::ast::Decl::Var(Box::new(swc_core::ecma::ast::VarDecl {
            span: DUMMY_SP,
            kind: swc_core::ecma::ast::VarDeclKind::Const,
            declare: false,
            decls: vec![swc_core::ecma::ast::VarDeclarator {
                span: DUMMY_SP,
                name: Pat::Ident(swc_core::ecma::ast::BindingIdent {
                    id: temp_var,
                    type_ann: None,
                }),
                init: Some(Box::new(scrutinee)),
                definite: false,
            }],
            ctxt: SyntaxContext::empty(),
        })));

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
}
