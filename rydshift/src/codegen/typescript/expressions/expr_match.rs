use super::TsCodegen;
use crate::codegen::Codegen;
use crate::codegen::shared::{ShimType, index_number};
use crate::semantic::{ResolvedExpression, ResolvedMatchArm, ResolvedPattern};
use convert_case::{Case, Casing};
use oxc_allocator::Vec as ArenaVec;
use oxc_ast::ast::{
    Argument, ArrowFunctionBody, BindingPattern, BindingProperty, Expression, FormalParameter,
    FormalParameterKind, FormalParameters, Ident, IdentifierName, NumberBase, ObjectPropertyKind,
    PropertyKey, PropertyKind, Statement, Str, SwitchCase, VariableDeclarationKind,
    VariableDeclarator,
};
use oxc_span::SPAN;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MatchKind {
    SimpleEnum,
    ComplexEnum,
    Result,
    Option,
    Literal,
    Other,
}

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_match_expr(
        &self,
        scrutinee: &ResolvedExpression,
        arms: &[ResolvedMatchArm],
    ) -> Expression<'a> {
        match self.determine_match_kind(arms) {
            MatchKind::SimpleEnum => self.compile_match_as_switch_simple(scrutinee, arms),
            MatchKind::Literal => self.compile_match_as_switch_literal(scrutinee, arms),
            MatchKind::ComplexEnum | MatchKind::Result if self.should_use_match_utility(arms) => {
                self.compile_match_as_utility_call(scrutinee, arms)
            }
            MatchKind::ComplexEnum | MatchKind::Result | MatchKind::Option | MatchKind::Other => {
                self.compile_match_as_if_chain(scrutinee, arms)
            }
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

    fn should_use_match_utility(&self, arms: &[ResolvedMatchArm]) -> bool {
        !arms
            .iter()
            .any(|arm| arm.guard.is_some() || !self.pattern_is_destructure_only(&arm.pattern))
    }

    fn pattern_is_destructure_only(&self, pattern: &ResolvedPattern) -> bool {
        use crate::semantic::EnumVariantPattern;

        match pattern {
            ResolvedPattern::Wildcard | ResolvedPattern::Identifier { .. } => true,
            ResolvedPattern::Tuple(patterns) | ResolvedPattern::TupleStruct { patterns, .. } => {
                patterns
                    .iter()
                    .all(|pattern| self.pattern_is_destructure_only(pattern))
            }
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

    fn compile_match_as_switch_simple(
        &self,
        scrutinee: &ResolvedExpression,
        arms: &[ResolvedMatchArm],
    ) -> Expression<'a> {
        let mut cases = ArenaVec::new_in(self);
        let mut default_statements = None;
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
                    default_statements = Some(body);
                }
                _ => {}
            }
        }
        if let Some(statements) = default_statements {
            cases.push(self.make_switch_case(None, statements));
        }
        self.wrap_switch_in_iife(self.compile_expr(scrutinee), cases)
    }

    fn compile_match_as_switch_literal(
        &self,
        scrutinee: &ResolvedExpression,
        arms: &[ResolvedMatchArm],
    ) -> Expression<'a> {
        let mut cases = ArenaVec::new_in(self);
        let mut default_statements = None;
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
                    default_statements = Some(body);
                }
                _ => {}
            }
        }
        if let Some(statements) = default_statements {
            cases.push(self.make_switch_case(None, statements));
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
            [Statement::new_variable_declaration(
                SPAN,
                VariableDeclarationKind::Const,
                [VariableDeclarator::new(
                    SPAN,
                    BindingPattern::new_binding_identifier(SPAN, temporary, self),
                    None,
                    Some(self.compile_expr(scrutinee)),
                    false,
                    self,
                )],
                false,
                self,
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
                    self.append_pattern_binding(&mut body, &arm.pattern, &temporary);
                }
            }
            self.finish_arm_body(
                &mut body,
                arm.guard.as_deref(),
                self.compile_expr(&arm.body),
            );
            if let Some(condition) = condition {
                statements.push(Statement::new_if_statement(
                    SPAN,
                    condition,
                    Statement::new_block_statement(SPAN, body, self),
                    None,
                    self,
                ));
            } else {
                statements.extend(body);
                if arm.guard.is_none() {
                    break;
                }
            }
        }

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
            [],
            false,
            self,
        )
    }

    fn append_pattern_binding(
        &self,
        statements: &mut ArenaVec<'a, Statement<'a>>,
        pattern: &ResolvedPattern,
        temporary: &Ident<'a>,
    ) {
        statements.push(Statement::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Const,
            [VariableDeclarator::new(
                SPAN,
                self.compile_pattern(pattern),
                None,
                Some(self.binding_source_expr(pattern, temporary)),
                false,
                self,
            )],
            false,
            self,
        ));
    }

    fn binding_source_expr(
        &self,
        pattern: &ResolvedPattern,
        temporary: &Ident<'a>,
    ) -> Expression<'a> {
        use crate::semantic::EnumVariantPattern;

        match pattern {
            ResolvedPattern::EnumVariant {
                enum_name,
                variant_name,
                variant_pattern: EnumVariantPattern::Tuple(patterns),
            } if enum_name == "Option" && variant_name == "Some" && patterns.len() == 1 => {
                Expression::new_identifier(SPAN, *temporary, self)
            }
            ResolvedPattern::EnumVariant {
                enum_name,
                variant_name,
                variant_pattern: EnumVariantPattern::Tuple(patterns),
            } if enum_name == "Result" && variant_name == "Ok" && patterns.len() == 1 => {
                Expression::new_static_member_expression(
                    SPAN,
                    Expression::new_identifier(SPAN, *temporary, self),
                    IdentifierName::new(SPAN, "value", self),
                    false,
                    self,
                )
            }
            ResolvedPattern::EnumVariant {
                enum_name,
                variant_name,
                variant_pattern: EnumVariantPattern::Tuple(patterns),
            } if enum_name == "Result" && variant_name == "Err" && patterns.len() == 1 => {
                Expression::new_static_member_expression(
                    SPAN,
                    Expression::new_identifier(SPAN, *temporary, self),
                    IdentifierName::new(SPAN, "error", self),
                    false,
                    self,
                )
            }
            _ => Expression::new_identifier(SPAN, *temporary, self),
        }
    }

    fn finish_arm_body(
        &self,
        statements: &mut ArenaVec<'a, Statement<'a>>,
        guard: Option<&ResolvedExpression>,
        body: Expression<'a>,
    ) {
        let return_statement = Statement::new_return_statement(SPAN, Some(body), self);
        if let Some(guard) = guard {
            statements.push(Statement::new_if_statement(
                SPAN,
                self.compile_expr(guard),
                Statement::new_block_statement(SPAN, [return_statement], self),
                None,
                self,
            ));
        } else {
            statements.push(return_statement);
        }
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
        let switch_statement = Statement::new_switch_statement(SPAN, discriminant, cases, self);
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
                ArrowFunctionBody::new_function_body(SPAN, [], [switch_statement], self),
                self,
            ),
            None,
            [],
            false,
            self,
        )
    }

    fn compile_match_as_utility_call(
        &self,
        scrutinee: &ResolvedExpression,
        arms: &[ResolvedMatchArm],
    ) -> Expression<'a> {
        self.shim_tracker().mark_used(ShimType::Match);
        Expression::new_call_expression(
            SPAN,
            Expression::new_identifier(SPAN, "match", self),
            None,
            [
                Argument::from(self.compile_expr(scrutinee)),
                Argument::from(self.build_match_handlers(arms)),
            ],
            false,
            self,
        )
    }

    fn build_match_handlers(&self, arms: &[ResolvedMatchArm]) -> Expression<'a> {
        let mut properties = ArenaVec::new_in(self);
        let mut processed_variants = HashSet::new();
        for arm in arms {
            let (handler_name, handler) = match &arm.pattern {
                ResolvedPattern::EnumVariant {
                    variant_name,
                    variant_pattern,
                    ..
                } => {
                    if !processed_variants.insert(variant_name.clone()) {
                        continue;
                    }
                    (
                        variant_name.clone(),
                        self.build_variant_handler(variant_pattern, &arm.body),
                    )
                }
                ResolvedPattern::Wildcard | ResolvedPattern::Identifier { .. } => {
                    ("_".to_string(), self.build_simple_handler(&arm.body))
                }
                ResolvedPattern::Literal(literal) => (
                    self.literal_to_string(literal),
                    self.build_simple_handler(&arm.body),
                ),
                _ => continue,
            };
            properties.push(ObjectPropertyKind::new_object_property(
                SPAN,
                PropertyKind::Init,
                PropertyKey::new_static_identifier(
                    SPAN,
                    Ident::from_str_in(&handler_name, self),
                    self,
                ),
                handler,
                false,
                false,
                false,
                self,
            ));
        }
        Expression::new_object_expression(SPAN, properties, self)
    }

    fn build_variant_handler(
        &self,
        variant_pattern: &crate::semantic::EnumVariantPattern,
        body: &ResolvedExpression,
    ) -> Expression<'a> {
        use crate::semantic::EnumVariantPattern;

        let final_body = self.compile_expr(body);
        match variant_pattern {
            EnumVariantPattern::Unit => self.make_arrow_fn(ArenaVec::new_in(self), final_body),
            EnumVariantPattern::Tuple(patterns) if patterns.is_empty() => {
                self.make_arrow_fn(ArenaVec::new_in(self), final_body)
            }
            EnumVariantPattern::Tuple(patterns) => self.make_arrow_fn_with_pattern(
                self.build_tuple_destructure_pattern_from_patterns(patterns),
                final_body,
            ),
            EnumVariantPattern::Struct(fields) if fields.is_empty() => {
                self.make_arrow_fn(ArenaVec::new_in(self), final_body)
            }
            EnumVariantPattern::Struct(fields) => self.make_arrow_fn_with_pattern(
                self.build_struct_destructure_pattern_from_fields(fields),
                final_body,
            ),
        }
    }

    fn build_simple_handler(&self, body: &ResolvedExpression) -> Expression<'a> {
        self.make_arrow_fn(ArenaVec::new_in(self), self.compile_expr(body))
    }

    pub(crate) fn make_arrow_fn(
        &self,
        params: ArenaVec<'a, FormalParameter<'a>>,
        body: Expression<'a>,
    ) -> Expression<'a> {
        Expression::new_arrow_function_expression(
            SPAN,
            false,
            None,
            FormalParameters::boxed(
                SPAN,
                FormalParameterKind::ArrowFormalParameters,
                params,
                None,
                self,
            ),
            None,
            ArrowFunctionBody::from(body),
            self,
        )
    }

    fn make_arrow_fn_with_pattern(
        &self,
        pattern: BindingPattern<'a>,
        body: Expression<'a>,
    ) -> Expression<'a> {
        self.make_arrow_fn(
            ArenaVec::from_iter_in(
                [FormalParameter::new(
                    SPAN,
                    [],
                    pattern,
                    None,
                    None,
                    false,
                    None,
                    false,
                    false,
                    self,
                )],
                self,
            ),
            body,
        )
    }

    fn build_tuple_destructure_pattern_from_patterns(
        &self,
        patterns: &[ResolvedPattern],
    ) -> BindingPattern<'a> {
        let properties = ArenaVec::from_iter_in(
            patterns.iter().enumerate().map(|(index, pattern)| {
                BindingProperty::new(
                    SPAN,
                    PropertyKey::new_numeric_literal(
                        SPAN,
                        index_number(index),
                        None,
                        NumberBase::Decimal,
                        self,
                    ),
                    self.compile_pattern(pattern),
                    false,
                    false,
                    self,
                )
            }),
            self,
        );
        BindingPattern::new_object_pattern(SPAN, properties, None, self)
    }

    fn build_struct_destructure_pattern_from_fields(
        &self,
        fields: &[(String, ResolvedPattern)],
    ) -> BindingPattern<'a> {
        let properties = ArenaVec::from_iter_in(
            fields.iter().map(|(field_name, pattern)| {
                let field_name = field_name.to_case(Case::Camel);
                let shorthand = matches!(
                    pattern,
                    ResolvedPattern::Identifier { name, .. }
                        if name.to_case(Case::Camel) == field_name
                );
                BindingProperty::new(
                    SPAN,
                    PropertyKey::new_static_identifier(
                        SPAN,
                        Ident::from_str_in(&field_name, self),
                        self,
                    ),
                    self.compile_pattern(pattern),
                    shorthand,
                    false,
                    self,
                )
            }),
            self,
        );
        BindingPattern::new_object_pattern(SPAN, properties, None, self)
    }

    fn literal_to_string(&self, literal: &crate::semantic::ResolvedLiteral) -> String {
        use crate::semantic::ResolvedLiteral;
        match literal {
            ResolvedLiteral::Number(value)
            | ResolvedLiteral::BigInt(value)
            | ResolvedLiteral::String(value) => value.clone(),
            ResolvedLiteral::Char(value) => value.to_string(),
            ResolvedLiteral::Bool(value) => value.to_string(),
            ResolvedLiteral::Unit => "undefined".to_string(),
            ResolvedLiteral::Null => "null".to_string(),
        }
    }
}
