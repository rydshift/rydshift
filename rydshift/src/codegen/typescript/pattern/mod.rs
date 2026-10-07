use crate::codegen::Codegen;
use crate::codegen::shared::index_number;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::SymbolInfo;
use crate::semantic::{EnumVariantPattern, ResolvedPattern};
use convert_case::{Case, Casing};
use oxc_allocator::{ArenaVec, CloneIn, GetAllocator};
use oxc_ast::ast::{
    BinaryOperator, BindingPattern, BindingProperty, BindingRestElement, Expression, Ident,
    IdentifierName, LogicalOperator, NumberBase, PropertyKey, Statement, TSType, TSTypeAnnotation,
    TSTypeName, VariableDeclarationKind, VariableDeclarator,
};
use oxc_span::SPAN;

use super::TsCodegen;

impl<'a> TsCodegen<'a> {
    /// Generate a condition for a pattern, or `None` for an unconditional pattern.
    pub(crate) fn compile_pattern_condition(
        &self,
        pattern: &ResolvedPattern,
        scrutinee: &Ident<'a>,
    ) -> Option<Expression<'a>> {
        self.compile_pattern_condition_for_expr(
            pattern,
            Expression::new_identifier(SPAN, *scrutinee, self),
        )
    }

    fn compile_pattern_condition_for_expr(
        &self,
        pattern: &ResolvedPattern,
        scrutinee: Expression<'a>,
    ) -> Option<Expression<'a>> {
        match pattern {
            ResolvedPattern::Wildcard | ResolvedPattern::Identifier { .. } => None,
            ResolvedPattern::At { subpattern, .. } => {
                self.compile_pattern_condition_for_expr(subpattern, scrutinee)
            }
            ResolvedPattern::Literal(literal) => {
                Some(self.eq_expr(scrutinee, self.compile_literal(literal, None)))
            }
            ResolvedPattern::Tuple(patterns) => {
                let mut conditions = vec![self.eq_expr(
                    self.length_expr(scrutinee.clone_in(self.allocator())),
                    self.number_expr(patterns.len()),
                )];
                for (index, subpattern) in patterns.iter().enumerate() {
                    if let Some(condition) = self.compile_pattern_condition_for_expr(
                        subpattern,
                        self.index_expr(scrutinee.clone_in(self.allocator()), index),
                    ) {
                        conditions.push(condition);
                    }
                }
                self.combine_conditions(LogicalOperator::And, conditions)
            }
            ResolvedPattern::TupleStruct { patterns, .. } => {
                let conditions = patterns
                    .iter()
                    .enumerate()
                    .filter_map(|(index, subpattern)| {
                        self.compile_pattern_condition_for_expr(
                            subpattern,
                            self.index_expr(scrutinee.clone_in(self.allocator()), index),
                        )
                    });
                self.combine_conditions(LogicalOperator::And, conditions.collect())
            }
            ResolvedPattern::Struct { fields, .. } => {
                let conditions = fields.iter().filter_map(|(field_name, subpattern)| {
                    self.compile_pattern_condition_for_expr(
                        subpattern,
                        self.field_expr(scrutinee.clone_in(self.allocator()), field_name),
                    )
                });
                self.combine_conditions(LogicalOperator::And, conditions.collect())
            }
            ResolvedPattern::Slice {
                front,
                middle,
                back,
            } => {
                let front_len = front.len();
                let back_len = back.len();
                let minimum_len = front_len + back_len;
                let length = self.length_expr(scrutinee.clone_in(self.allocator()));
                let mut conditions = vec![if middle.is_some() || (front_len > 0 && back_len > 0) {
                    Expression::new_binary_expression(
                        SPAN,
                        length,
                        BinaryOperator::GreaterEqualThan,
                        self.number_expr(minimum_len),
                        self,
                    )
                } else {
                    self.eq_expr(length, self.number_expr(front_len))
                }];

                for (index, subpattern) in front.iter().enumerate() {
                    if let Some(condition) = self.compile_pattern_condition_for_expr(
                        subpattern,
                        self.index_expr(scrutinee.clone_in(self.allocator()), index),
                    ) {
                        conditions.push(condition);
                    }
                }

                for (index, subpattern) in back.iter().enumerate() {
                    let offset = back_len - index;
                    let computed_index = Expression::new_binary_expression(
                        SPAN,
                        self.length_expr(scrutinee.clone_in(self.allocator())),
                        BinaryOperator::Subtraction,
                        self.number_expr(offset),
                        self,
                    );
                    if let Some(condition) = self.compile_pattern_condition_for_expr(
                        subpattern,
                        Expression::new_computed_member_expression(
                            SPAN,
                            scrutinee.clone_in(self.allocator()),
                            computed_index,
                            false,
                            self,
                        ),
                    ) {
                        conditions.push(condition);
                    }
                }
                self.combine_conditions(LogicalOperator::And, conditions)
            }
            ResolvedPattern::Or(patterns) => {
                let mut conditions = Vec::new();
                for subpattern in patterns {
                    conditions.push(self.compile_pattern_condition_for_expr(
                        subpattern,
                        scrutinee.clone_in(self.allocator()),
                    )?);
                }
                self.combine_conditions(LogicalOperator::Or, conditions)
            }
            ResolvedPattern::Range {
                start,
                end,
                inclusive,
            } => {
                let end_operator = if *inclusive {
                    BinaryOperator::LessEqualThan
                } else {
                    BinaryOperator::LessThan
                };
                Some(Expression::new_logical_expression(
                    SPAN,
                    Expression::new_binary_expression(
                        SPAN,
                        scrutinee.clone_in(self.allocator()),
                        BinaryOperator::GreaterEqualThan,
                        self.compile_expr(start),
                        self,
                    ),
                    LogicalOperator::And,
                    Expression::new_binary_expression(
                        SPAN,
                        scrutinee,
                        end_operator,
                        self.compile_expr(end),
                        self,
                    ),
                    self,
                ))
            }
            ResolvedPattern::EnumVariant {
                enum_name,
                variant_name,
                variant_pattern,
            } => self.compile_enum_pattern_condition(
                enum_name,
                variant_name,
                variant_pattern,
                scrutinee,
            ),
        }
    }

    fn compile_enum_pattern_condition(
        &self,
        enum_name: &str,
        variant_name: &str,
        variant_pattern: &EnumVariantPattern,
        scrutinee: Expression<'a>,
    ) -> Option<Expression<'a>> {
        match (enum_name, variant_name, variant_pattern) {
            ("Option", "Some", EnumVariantPattern::Tuple(patterns)) => {
                let mut conditions = vec![Expression::new_binary_expression(
                    SPAN,
                    scrutinee.clone_in(self.allocator()),
                    BinaryOperator::StrictInequality,
                    Expression::new_null_literal(SPAN, self),
                    self,
                )];
                if let Some(pattern) = patterns.first()
                    && let Some(condition) = self.compile_pattern_condition_for_expr(
                        pattern,
                        scrutinee.clone_in(self.allocator()),
                    )
                {
                    conditions.push(condition);
                }
                self.combine_conditions(LogicalOperator::And, conditions)
            }
            ("Option", "None", _) => {
                Some(self.eq_expr(scrutinee, Expression::new_null_literal(SPAN, self)))
            }
            ("Result", result_variant, EnumVariantPattern::Tuple(patterns)) => {
                let (ok_value, value_field) = if result_variant == "Ok" {
                    (true, "value")
                } else if result_variant == "Err" {
                    (false, "error")
                } else {
                    return self.compile_user_enum_pattern_condition(
                        enum_name,
                        variant_name,
                        variant_pattern,
                        scrutinee,
                    );
                };
                let mut conditions = vec![self.eq_expr(
                    self.field_expr(scrutinee.clone_in(self.allocator()), "ok"),
                    Expression::new_boolean_literal(SPAN, ok_value, self),
                )];
                if let Some(pattern) = patterns.first()
                    && let Some(condition) = self.compile_pattern_condition_for_expr(
                        pattern,
                        self.field_expr(scrutinee.clone_in(self.allocator()), value_field),
                    )
                {
                    conditions.push(condition);
                }
                self.combine_conditions(LogicalOperator::And, conditions)
            }
            _ => self.compile_user_enum_pattern_condition(
                enum_name,
                variant_name,
                variant_pattern,
                scrutinee,
            ),
        }
    }

    fn compile_user_enum_pattern_condition(
        &self,
        enum_name: &str,
        variant_name: &str,
        variant_pattern: &EnumVariantPattern,
        scrutinee: Expression<'a>,
    ) -> Option<Expression<'a>> {
        let tag_target = if self.is_simple_enum(enum_name) {
            scrutinee.clone_in(self.allocator())
        } else {
            self.field_expr(scrutinee.clone_in(self.allocator()), "tag")
        };
        let mut conditions = vec![self.eq_expr(
            tag_target,
            Expression::new_string_literal(
                SPAN,
                oxc_ast::ast::Str::from_str_in(variant_name, self),
                None,
                self,
            ),
        )];

        match variant_pattern {
            EnumVariantPattern::Unit => {}
            EnumVariantPattern::Tuple(patterns) => {
                for (index, subpattern) in patterns.iter().enumerate() {
                    if let Some(condition) = self.compile_pattern_condition_for_expr(
                        subpattern,
                        self.index_expr(scrutinee.clone_in(self.allocator()), index),
                    ) {
                        conditions.push(condition);
                    }
                }
            }
            EnumVariantPattern::Struct(fields) => {
                for (field_name, subpattern) in fields {
                    if let Some(condition) = self.compile_pattern_condition_for_expr(
                        subpattern,
                        self.field_expr(scrutinee.clone_in(self.allocator()), field_name),
                    ) {
                        conditions.push(condition);
                    }
                }
            }
        }
        self.combine_conditions(LogicalOperator::And, conditions)
    }

    fn combine_conditions(
        &self,
        operator: LogicalOperator,
        conditions: Vec<Expression<'a>>,
    ) -> Option<Expression<'a>> {
        let mut conditions = conditions.into_iter();
        let first = conditions.next()?;
        Some(conditions.fold(first, |left, right| {
            Expression::new_logical_expression(SPAN, left, operator, right, self)
        }))
    }

    fn eq_expr(&self, left: Expression<'a>, right: Expression<'a>) -> Expression<'a> {
        Expression::new_binary_expression(SPAN, left, BinaryOperator::StrictEquality, right, self)
    }

    fn number_expr(&self, value: usize) -> Expression<'a> {
        Expression::new_numeric_literal(SPAN, index_number(value), None, NumberBase::Decimal, self)
    }

    fn length_expr(&self, target: Expression<'a>) -> Expression<'a> {
        self.field_expr(target, "length")
    }

    fn index_expr(&self, target: Expression<'a>, index: usize) -> Expression<'a> {
        Expression::new_computed_member_expression(
            SPAN,
            target,
            self.number_expr(index),
            false,
            self,
        )
    }

    fn field_expr(&self, target: Expression<'a>, field_name: &str) -> Expression<'a> {
        let field_name = field_name.to_case(Case::Camel);
        Expression::new_static_member_expression(
            SPAN,
            target,
            IdentifierName::new(SPAN, Ident::from_str_in(&field_name, self), self),
            false,
            self,
        )
    }

    pub(crate) fn compile_slice_pattern_bindings(
        &self,
        statements: &mut ArenaVec<'a, Statement<'a>>,
        front: &[ResolvedPattern],
        back: &[ResolvedPattern],
        scrutinee: &Ident<'a>,
    ) {
        for (index, pattern) in front.iter().enumerate() {
            if Self::pattern_has_bindings(pattern) {
                statements.push(self.pattern_binding_statement(
                    self.compile_pattern(pattern),
                    self.index_expr(Expression::new_identifier(SPAN, *scrutinee, self), index),
                ));
            }
        }

        let back_len = back.len();
        for (index, pattern) in back.iter().enumerate() {
            if Self::pattern_has_bindings(pattern) {
                let offset = back_len - index;
                let computed_index = Expression::new_binary_expression(
                    SPAN,
                    self.length_expr(Expression::new_identifier(SPAN, *scrutinee, self)),
                    BinaryOperator::Subtraction,
                    self.number_expr(offset),
                    self,
                );
                statements.push(self.pattern_binding_statement(
                    self.compile_pattern(pattern),
                    Expression::new_computed_member_expression(
                        SPAN,
                        Expression::new_identifier(SPAN, *scrutinee, self),
                        computed_index,
                        false,
                        self,
                    ),
                ));
            }
        }
    }

    fn pattern_binding_statement(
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

    pub(crate) fn pattern_has_bindings(pattern: &ResolvedPattern) -> bool {
        match pattern {
            ResolvedPattern::Identifier { .. } | ResolvedPattern::At { .. } => true,
            ResolvedPattern::Tuple(patterns)
            | ResolvedPattern::TupleStruct { patterns, .. }
            | ResolvedPattern::Or(patterns) => patterns.iter().any(Self::pattern_has_bindings),
            ResolvedPattern::Struct { fields, .. } => fields
                .iter()
                .any(|(_, pattern)| Self::pattern_has_bindings(pattern)),
            ResolvedPattern::Slice {
                front,
                middle,
                back,
            } => {
                front.iter().any(Self::pattern_has_bindings)
                    || middle.is_some()
                    || back.iter().any(Self::pattern_has_bindings)
            }
            ResolvedPattern::EnumVariant {
                variant_pattern, ..
            } => match variant_pattern {
                EnumVariantPattern::Unit => false,
                EnumVariantPattern::Tuple(patterns) => {
                    patterns.iter().any(Self::pattern_has_bindings)
                }
                EnumVariantPattern::Struct(fields) => fields
                    .iter()
                    .any(|(_, pattern)| Self::pattern_has_bindings(pattern)),
            },
            ResolvedPattern::Wildcard
            | ResolvedPattern::Literal(_)
            | ResolvedPattern::Range { .. } => false,
        }
    }

    pub(crate) fn compile_pattern_with_type(
        &self,
        pattern: &ResolvedPattern,
        _type_compiler: &TypeCompiler<'_, 'a>,
    ) -> BindingPattern<'a> {
        self.compile_pattern(pattern)
    }

    pub(crate) fn pattern_to_destructuring_pat(
        &self,
        pattern: &ResolvedPattern,
    ) -> Option<BindingPattern<'a>> {
        match pattern {
            ResolvedPattern::Identifier { .. }
            | ResolvedPattern::Tuple(_)
            | ResolvedPattern::TupleStruct { .. }
            | ResolvedPattern::Struct { .. }
            | ResolvedPattern::Slice { .. }
            | ResolvedPattern::At { .. } => Some(self.compile_pattern(pattern)),
            ResolvedPattern::Wildcard
            | ResolvedPattern::Literal(_)
            | ResolvedPattern::Range { .. }
            | ResolvedPattern::Or(_)
            | ResolvedPattern::EnumVariant { .. } => None,
        }
    }

    pub(crate) fn pattern_type_annotation(
        &self,
        pattern: &ResolvedPattern,
    ) -> Option<oxc_allocator::ArenaBox<'a, TSTypeAnnotation<'a>>> {
        let ResolvedPattern::TupleStruct { struct_name, .. } = pattern else {
            return None;
        };
        Some(TSTypeAnnotation::boxed(
            SPAN,
            TSType::new_ts_type_reference(
                SPAN,
                TSTypeName::new_identifier_reference(
                    SPAN,
                    Ident::from_str_in(struct_name, self),
                    self,
                ),
                None,
                self,
            ),
            self,
        ))
    }

    pub(crate) fn compile_pattern(&self, pattern: &ResolvedPattern) -> BindingPattern<'a> {
        match pattern {
            ResolvedPattern::Identifier { name, .. } | ResolvedPattern::At { name, .. } => {
                let name = if name.starts_with('_') {
                    name.clone()
                } else {
                    name.to_case(Case::Camel)
                };
                BindingPattern::new_binding_identifier(SPAN, Ident::from_str_in(&name, self), self)
            }
            ResolvedPattern::Tuple(elements) => self.array_binding_pattern(elements, None),
            ResolvedPattern::TupleStruct {
                struct_name: _,
                patterns,
            } => self.numeric_object_binding_pattern(patterns),
            ResolvedPattern::Struct { fields, .. } => self.named_object_binding_pattern(fields),
            ResolvedPattern::Wildcard => self.wildcard_binding_pattern(),
            ResolvedPattern::Slice { front, middle, .. } => {
                let rest = middle.as_ref().and_then(|symbol_id| {
                    let SymbolInfo::Variable { name, .. } =
                        self.module.symbol_table.get(*symbol_id)?
                    else {
                        return None;
                    };
                    let name = if name.starts_with('_') {
                        name.clone()
                    } else {
                        name.to_case(Case::Camel)
                    };
                    Some(BindingRestElement::boxed(
                        SPAN,
                        BindingPattern::new_binding_identifier(
                            SPAN,
                            Ident::from_str_in(&name, self),
                            self,
                        ),
                        self,
                    ))
                });
                self.array_binding_pattern(front, rest)
            }
            ResolvedPattern::EnumVariant {
                enum_name,
                variant_pattern,
                ..
            } => match variant_pattern {
                EnumVariantPattern::Unit => self.wildcard_binding_pattern(),
                EnumVariantPattern::Tuple(patterns) => {
                    if (enum_name == "Option" || enum_name == "Result")
                        && let Some(pattern) = patterns.first()
                        && patterns.len() == 1
                    {
                        self.compile_pattern(pattern)
                    } else if enum_name == "Option" || enum_name == "Result" {
                        self.array_binding_pattern(patterns, None)
                    } else {
                        self.numeric_object_binding_pattern(patterns)
                    }
                }
                EnumVariantPattern::Struct(fields) => self.named_object_binding_pattern(fields),
            },
            ResolvedPattern::Literal(_)
            | ResolvedPattern::Range { .. }
            | ResolvedPattern::Or(_) => self.wildcard_binding_pattern(),
        }
    }

    fn wildcard_binding_pattern(&self) -> BindingPattern<'a> {
        let name = self.unique_wildcard();
        BindingPattern::new_binding_identifier(SPAN, Ident::from_str_in(&name, self), self)
    }

    fn array_binding_pattern(
        &self,
        patterns: &[ResolvedPattern],
        rest: Option<oxc_allocator::ArenaBox<'a, BindingRestElement<'a>>>,
    ) -> BindingPattern<'a> {
        let elements = ArenaVec::from_iter_in(
            patterns
                .iter()
                .map(|pattern| Some(self.compile_pattern(pattern))),
            self,
        );
        BindingPattern::new_array_pattern(SPAN, elements, rest, self)
    }

    fn numeric_object_binding_pattern(&self, patterns: &[ResolvedPattern]) -> BindingPattern<'a> {
        let properties = patterns.iter().enumerate().map(|(index, pattern)| {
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
                true,
                self,
            )
        });
        BindingPattern::new_object_pattern(
            SPAN,
            ArenaVec::from_iter_in(properties, self),
            None,
            self,
        )
    }

    fn named_object_binding_pattern(
        &self,
        fields: &[(String, ResolvedPattern)],
    ) -> BindingPattern<'a> {
        let properties = fields.iter().map(|(field_name, subpattern)| {
            let field_name = field_name.to_case(Case::Camel);
            let shorthand = matches!(
                subpattern,
                ResolvedPattern::Identifier { name, .. }
                    if field_name == if name.starts_with('_') {
                        name.clone()
                    } else {
                        name.to_case(Case::Camel)
                    }
            );
            BindingProperty::new(
                SPAN,
                PropertyKey::new_static_identifier(
                    SPAN,
                    Ident::from_str_in(&field_name, self),
                    self,
                ),
                self.compile_pattern(subpattern),
                shorthand,
                false,
                self,
            )
        });
        BindingPattern::new_object_pattern(
            SPAN,
            ArenaVec::from_iter_in(properties, self),
            None,
            self,
        )
    }
}
