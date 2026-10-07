use super::JsCodegen;
use crate::codegen::Codegen;
use crate::semantic::{ResolvedExpression, ResolvedMatchArm, ResolvedPattern};
use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
    Argument, ArrowFunctionBody, BindingPattern, Expression, FormalParameterKind, FormalParameters,
    Ident, IdentifierName, Statement, Str, SwitchCase, VariableDeclarationKind, VariableDeclarator,
};
use oxc_span::SPAN;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MatchKind {
    SimpleEnum,
    ComplexEnum,
    Result,
    Option,
    Literal,
    Other,
}

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_match_expr(
        &self,
        scrutinee: &ResolvedExpression,
        arms: &[ResolvedMatchArm],
    ) -> Expression<'a> {
        match self.determine_match_kind(arms) {
            MatchKind::SimpleEnum => self.compile_match_as_switch_simple(scrutinee, arms),
            MatchKind::ComplexEnum => self.compile_match_as_switch_tag(scrutinee, arms),
            MatchKind::Result => self.compile_match_as_switch_result(scrutinee, arms),
            MatchKind::Option => self.compile_match_as_switch_option(scrutinee, arms),
            MatchKind::Literal => self.compile_match_as_switch_literal(scrutinee, arms),
            MatchKind::Other => self.compile_match_as_if_chain(scrutinee, arms),
        }
    }

    fn determine_match_kind(&self, arms: &[ResolvedMatchArm]) -> MatchKind {
        let Some(first_arm) = arms.first() else {
            return MatchKind::Other;
        };
        match &first_arm.pattern {
            ResolvedPattern::EnumVariant { enum_name, .. } if enum_name == "Option" => {
                MatchKind::Option
            }
            ResolvedPattern::EnumVariant { enum_name, .. } if enum_name == "Result" => {
                MatchKind::Result
            }
            ResolvedPattern::EnumVariant { .. } if self.is_simple_enum_match(arms) => {
                MatchKind::SimpleEnum
            }
            ResolvedPattern::EnumVariant { .. } => MatchKind::ComplexEnum,
            ResolvedPattern::Literal(_) => MatchKind::Literal,
            _ => MatchKind::Other,
        }
    }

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

    fn compile_match_as_switch_simple(
        &self,
        scrutinee: &ResolvedExpression,
        arms: &[ResolvedMatchArm],
    ) -> Expression<'a> {
        let mut cases = ArenaVec::new_in(self);
        let mut default_body = None;
        for arm in arms {
            let body = ArenaVec::from_iter_in(
                [Statement::new_return_statement(
                    SPAN,
                    Some(self.compile_expr(&arm.body)),
                    self,
                )],
                self,
            );
            match &arm.pattern {
                ResolvedPattern::EnumVariant { variant_name, .. } => {
                    cases.push(self.make_switch_case(
                        Some(Expression::new_string_literal(
                            SPAN,
                            Str::from_str_in(variant_name, self),
                            None,
                            self,
                        )),
                        body,
                    ));
                }
                ResolvedPattern::Wildcard | ResolvedPattern::Identifier { .. } => {
                    default_body = Some(body);
                }
                _ => {}
            }
        }
        if let Some(body) = default_body {
            cases.push(self.make_switch_case(None, body));
        }
        self.wrap_switch_in_iife(self.compile_expr(scrutinee), cases)
    }

    fn compile_match_as_switch_tag(
        &self,
        scrutinee: &ResolvedExpression,
        arms: &[ResolvedMatchArm],
    ) -> Expression<'a> {
        let temporary = Ident::from_str_in("__match", self);
        let mut variant_arms: HashMap<String, Vec<&ResolvedMatchArm>> = HashMap::new();
        let mut wildcard_arm = None;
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

        let mut cases = ArenaVec::new_in(self);
        let mut processed_variants = HashSet::new();
        for arm in arms {
            let ResolvedPattern::EnumVariant { variant_name, .. } = &arm.pattern else {
                continue;
            };
            if !processed_variants.insert(variant_name.clone()) {
                continue;
            }
            let Some(grouped_arms) = variant_arms.get(variant_name) else {
                continue;
            };
            cases.push(self.make_switch_case(
                Some(Expression::new_string_literal(
                    SPAN,
                    Str::from_str_in(variant_name, self),
                    None,
                    self,
                )),
                self.compile_variant_case_body(grouped_arms, temporary),
            ));
        }
        if let Some(arm) = wildcard_arm {
            cases.push(self.make_switch_case(
                None,
                ArenaVec::from_iter_in(
                    [Statement::new_return_statement(
                        SPAN,
                        Some(self.compile_expr(&arm.body)),
                        self,
                    )],
                    self,
                ),
            ));
        }
        self.wrap_switch_in_iife_with_binding(
            self.compile_expr(scrutinee),
            temporary,
            self.temporary_property(temporary, "tag"),
            cases,
        )
    }

    fn compile_match_as_switch_result(
        &self,
        scrutinee: &ResolvedExpression,
        arms: &[ResolvedMatchArm],
    ) -> Expression<'a> {
        let temporary = Ident::from_str_in("__match", self);
        let mut ok_arms = Vec::new();
        let mut error_arms = Vec::new();
        for arm in arms {
            if let ResolvedPattern::EnumVariant { variant_name, .. } = &arm.pattern {
                if variant_name == "Ok" {
                    ok_arms.push(arm);
                } else if variant_name == "Err" {
                    error_arms.push(arm);
                }
            }
        }
        let mut cases = ArenaVec::new_in(self);
        if !ok_arms.is_empty() {
            cases.push(self.make_switch_case(
                Some(Expression::new_boolean_literal(SPAN, true, self)),
                self.compile_variant_case_body(&ok_arms, temporary),
            ));
        }
        if !error_arms.is_empty() {
            cases.push(self.make_switch_case(
                Some(Expression::new_boolean_literal(SPAN, false, self)),
                self.compile_variant_case_body(&error_arms, temporary),
            ));
        }
        self.wrap_switch_in_iife_with_binding(
            self.compile_expr(scrutinee),
            temporary,
            self.temporary_property(temporary, "ok"),
            cases,
        )
    }

    fn compile_match_as_switch_option(
        &self,
        scrutinee: &ResolvedExpression,
        arms: &[ResolvedMatchArm],
    ) -> Expression<'a> {
        self.compile_match_as_if_chain(scrutinee, arms)
    }

    fn compile_match_as_switch_literal(
        &self,
        scrutinee: &ResolvedExpression,
        arms: &[ResolvedMatchArm],
    ) -> Expression<'a> {
        let mut cases = ArenaVec::new_in(self);
        let mut default_body = None;
        for arm in arms {
            let body = ArenaVec::from_iter_in(
                [Statement::new_return_statement(
                    SPAN,
                    Some(self.compile_expr(&arm.body)),
                    self,
                )],
                self,
            );
            match &arm.pattern {
                ResolvedPattern::Literal(literal) => cases
                    .push(self.make_switch_case(Some(self.compile_literal(literal, None)), body)),
                ResolvedPattern::Wildcard | ResolvedPattern::Identifier { .. } => {
                    default_body = Some(body);
                }
                _ => {}
            }
        }
        if let Some(body) = default_body {
            cases.push(self.make_switch_case(None, body));
        }
        self.wrap_switch_in_iife(self.compile_expr(scrutinee), cases)
    }

    fn compile_match_as_if_chain(
        &self,
        scrutinee: &ResolvedExpression,
        arms: &[ResolvedMatchArm],
    ) -> Expression<'a> {
        let temporary = Ident::from_str_in("__match", self);
        let mut statements = ArenaVec::from_iter_in(
            [self.const_binding(
                BindingPattern::new_binding_identifier(SPAN, temporary, self),
                self.compile_expr(scrutinee),
            )],
            self,
        );

        for arm in arms {
            let condition = self.compile_pattern_condition(&arm.pattern, &temporary);
            let mut body = ArenaVec::new_in(self);
            if Self::pattern_has_bindings(&arm.pattern) {
                if let ResolvedPattern::Slice { front, back, .. } = &arm.pattern
                    && !back.is_empty()
                {
                    self.compile_slice_pattern_bindings(&mut body, front, back, &temporary);
                } else {
                    body.push(self.const_binding(
                        self.compile_pattern(&arm.pattern),
                        Expression::new_identifier(SPAN, temporary, self),
                    ));
                }
            }

            let arm_expression = self.compile_expr(&arm.body);
            if let Some(guard) = &arm.guard {
                statements.push(Statement::new_if_statement(
                    SPAN,
                    self.compile_expr(guard),
                    Statement::new_block_statement(
                        SPAN,
                        [Statement::new_return_statement(
                            SPAN,
                            Some(arm_expression),
                            self,
                        )],
                        self,
                    ),
                    None,
                    self,
                ));
            } else {
                body.push(Statement::new_return_statement(
                    SPAN,
                    Some(arm_expression),
                    self,
                ));
            }

            if let Some(pattern_condition) = condition {
                statements.push(Statement::new_if_statement(
                    SPAN,
                    pattern_condition,
                    Statement::new_block_statement(SPAN, body, self),
                    None,
                    self,
                ));
            } else {
                statements.extend(body);
                break;
            }
        }
        self.call_zero_parameter_iife(statements)
    }

    fn compile_variant_case_body(
        &self,
        arms: &[&ResolvedMatchArm],
        temporary: Ident<'a>,
    ) -> ArenaVec<'a, Statement<'a>> {
        let mut statements = ArenaVec::new_in(self);
        if let Some(arm) = arms
            .iter()
            .find(|arm| Self::pattern_has_bindings(&arm.pattern))
        {
            statements.push(self.const_binding(
                self.compile_pattern(&arm.pattern),
                Expression::new_identifier(SPAN, temporary, self),
            ));
        }
        for arm in arms {
            let body_expression = self.compile_expr(&arm.body);
            if let Some(guard) = &arm.guard {
                statements.push(Statement::new_if_statement(
                    SPAN,
                    self.compile_expr(guard),
                    Statement::new_block_statement(
                        SPAN,
                        [Statement::new_return_statement(
                            SPAN,
                            Some(body_expression),
                            self,
                        )],
                        self,
                    ),
                    None,
                    self,
                ));
            } else {
                statements.push(Statement::new_return_statement(
                    SPAN,
                    Some(body_expression),
                    self,
                ));
            }
        }
        statements
    }

    fn make_switch_case(
        &self,
        test: Option<Expression<'a>>,
        body: ArenaVec<'a, Statement<'a>>,
    ) -> SwitchCase<'a> {
        SwitchCase::new(
            SPAN,
            test,
            [Statement::new_block_statement(SPAN, body, self)],
            self,
        )
    }

    fn wrap_switch_in_iife(
        &self,
        discriminant: Expression<'a>,
        cases: ArenaVec<'a, SwitchCase<'a>>,
    ) -> Expression<'a> {
        self.call_zero_parameter_iife(ArenaVec::from_iter_in(
            [Statement::new_switch_statement(
                SPAN,
                discriminant,
                cases,
                self,
            )],
            self,
        ))
    }

    fn wrap_switch_in_iife_with_binding(
        &self,
        scrutinee: Expression<'a>,
        temporary: Ident<'a>,
        discriminant: Expression<'a>,
        cases: ArenaVec<'a, SwitchCase<'a>>,
    ) -> Expression<'a> {
        self.call_zero_parameter_iife(ArenaVec::from_iter_in(
            [
                self.const_binding(
                    BindingPattern::new_binding_identifier(SPAN, temporary, self),
                    scrutinee,
                ),
                Statement::new_switch_statement(SPAN, discriminant, cases, self),
            ],
            self,
        ))
    }

    fn call_zero_parameter_iife(&self, statements: ArenaVec<'a, Statement<'a>>) -> Expression<'a> {
        Expression::new_call_expression(
            SPAN,
            Expression::new_arrow_function_expression(
                SPAN,
                false,
                None,
                FormalParameters::boxed(
                    SPAN,
                    FormalParameterKind::ArrowFormalParameters,
                    [],
                    None,
                    self,
                ),
                None,
                ArrowFunctionBody::new_function_body(SPAN, [], statements, self),
                self,
            ),
            None,
            ArenaVec::<Argument<'a>>::new_in(self),
            false,
            self,
        )
    }

    fn const_binding(
        &self,
        pattern: BindingPattern<'a>,
        initializer: Expression<'a>,
    ) -> Statement<'a> {
        Statement::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Const,
            [VariableDeclarator::new(
                SPAN,
                pattern,
                None,
                Some(initializer),
                false,
                self,
            )],
            false,
            self,
        )
    }

    fn temporary_property(&self, temporary: Ident<'a>, property: &str) -> Expression<'a> {
        Expression::new_static_member_expression(
            SPAN,
            Expression::new_identifier(SPAN, temporary, self),
            IdentifierName::new(SPAN, Ident::from_str_in(property, self), self),
            false,
            self,
        )
    }
}
