//! Statement code generation for resolved statements.

use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
    Argument, BindingIdentifier, BindingPattern, Expression, FormalParameter, FormalParameterKind,
    FormalParameters, FunctionBody, FunctionType, Ident, IdentifierName, ObjectPropertyKind,
    PropertyKey, PropertyKind, Statement, UnaryOperator, VariableDeclarationKind,
    VariableDeclarator,
};
use oxc_span::SPAN;

use crate::codegen::Codegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::codegen::shared::JsProperty;
use crate::registry::{ResolvedType, SymbolInfo};
use crate::semantic::{
    ResolvedBlock, ResolvedExpression, ResolvedExpressionKind, ResolvedItem, ResolvedPattern,
    ResolvedStatement,
};
use convert_case::{Case, Casing};

use super::JsCodegen;

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_statement(
        &self,
        statement: &ResolvedStatement,
    ) -> ArenaVec<'a, Statement<'a>> {
        match statement {
            ResolvedStatement::Let {
                pattern,
                initializer,
                ..
            } => self.compile_let_stmt(pattern, initializer.as_deref()),
            ResolvedStatement::Expression(expression) => {
                if let ResolvedExpressionKind::Return(inner) = &expression.kind {
                    ArenaVec::from_array_in(
                        [Statement::new_return_statement(
                            SPAN,
                            inner.as_ref().map(|value| self.compile_expr(value)),
                            self,
                        )],
                        self,
                    )
                } else if let ResolvedExpressionKind::If {
                    condition,
                    then_block,
                    else_block,
                } = &expression.kind
                {
                    self.compile_if_stmt(condition, then_block, else_block.as_ref())
                } else {
                    ArenaVec::from_array_in(
                        [Statement::new_expression_statement(
                            SPAN,
                            self.compile_expr(expression),
                            self,
                        )],
                        self,
                    )
                }
            }
            ResolvedStatement::Item(item) => self.compile_local_item(item),
        }
    }

    fn compile_local_item(&self, item: &ResolvedItem) -> ArenaVec<'a, Statement<'a>> {
        let ResolvedItem::Function { id, body } = item else {
            return ArenaVec::new_in(self);
        };
        let Some(SymbolInfo::Function {
            name,
            signature,
            generics,
            param_patterns,
            ..
        }) = self.module.symbol_table.get(*id)
        else {
            return ArenaVec::new_in(self);
        };

        let type_compiler =
            TypeCompiler::with_generics_and_shim_tracker(generics, self.shim_tracker());
        let mut jsdoc_lines = Vec::new();
        for generic in generics {
            if !TypeCompiler::has_arithmetic_bounds(&generic.bounds) {
                if let Some(constraint) = type_compiler.compile_trait_bounds(&generic.bounds) {
                    jsdoc_lines.push(format!("@template {{{}}} {}", constraint, generic.name));
                } else {
                    jsdoc_lines.push(format!("@template {}", generic.name));
                }
            }
        }
        for (param_name, param_type) in signature
            .param_names
            .iter()
            .zip(signature.param_types.iter())
        {
            let output_name = if param_name.starts_with('_') {
                param_name.clone()
            } else {
                param_name.to_case(Case::Camel)
            };
            jsdoc_lines.push(format!(
                "@param {{{}}} {}",
                type_compiler.compile(param_type),
                output_name
            ));
        }
        jsdoc_lines.push(format!(
            "@returns {{{}}}",
            type_compiler.compile(&signature.return_type)
        ));

        let params = ArenaVec::from_iter_in(
            signature.param_names.iter().map(|param_name| {
                let output_name = if param_name.starts_with('_') {
                    param_name.clone()
                } else {
                    param_name.to_case(Case::Camel)
                };
                FormalParameter::new(
                    SPAN,
                    [],
                    BindingPattern::new_binding_identifier(
                        SPAN,
                        Ident::from_str_in(&output_name, self),
                        self,
                    ),
                    None,
                    None,
                    false,
                    None,
                    false,
                    false,
                    self,
                )
            }),
            self,
        );
        let mut statements =
            self.generate_destructuring_statements(&signature.param_names, param_patterns);
        statements.extend(self.compile_block(body));
        let span = self.jsdoc(&jsdoc_lines);

        ArenaVec::from_array_in(
            [Statement::new_function_declaration(
                span,
                FunctionType::FunctionDeclaration,
                Some(BindingIdentifier::new(
                    SPAN,
                    Ident::from_str_in(&name.to_case(Case::Camel), self),
                    self,
                )),
                false,
                false,
                false,
                None,
                None,
                FormalParameters::boxed(
                    SPAN,
                    FormalParameterKind::FormalParameter,
                    params,
                    None,
                    self,
                ),
                None,
                Some(FunctionBody::boxed(SPAN, [], statements, self)),
                self,
            )],
            self,
        )
    }

    fn compile_let_stmt(
        &self,
        pattern: &ResolvedPattern,
        initializer: Option<&ResolvedExpression>,
    ) -> ArenaVec<'a, Statement<'a>> {
        if initializer.is_none()
            && (matches!(pattern, ResolvedPattern::Wildcard)
                || matches!(pattern, ResolvedPattern::Identifier { name, .. } if name.starts_with('_')))
        {
            return ArenaVec::new_in(self);
        }
        if let Some(initializer) = initializer
            && let ResolvedExpressionKind::Try(inner) = &initializer.kind
        {
            return self.compile_let_with_try(pattern, inner);
        }

        let declared_type = self.get_variable_type_from_pattern(pattern);
        let init = initializer.map(|expression| {
            if let ResolvedExpressionKind::StdTypeConstructor {
                type_name,
                method_name,
                args,
            } = &expression.kind
            {
                self.compile_std_type_constructor(type_name, method_name, args, &declared_type)
            } else if let ResolvedExpressionKind::MethodCall {
                receiver,
                method_name,
                ..
            } = &expression.kind
                && method_name == "collect"
                && let ResolvedExpressionKind::Range {
                    start,
                    end,
                    inclusive,
                } = &receiver.kind
            {
                self.compile_range_expr(
                    start.as_deref(),
                    end.as_deref(),
                    *inclusive,
                    &declared_type,
                )
            } else {
                self.compile_expr(expression)
            }
        });
        ArenaVec::from_array_in(
            [self.variable_statement(
                Self::variable_kind(pattern),
                self.compile_pattern(pattern),
                init,
            )],
            self,
        )
    }

    fn get_variable_type_from_pattern(&self, pattern: &ResolvedPattern) -> ResolvedType {
        if let ResolvedPattern::Identifier { id, .. } = pattern
            && let Some(SymbolInfo::Variable { ty, .. }) = self.module.symbol_table.get(*id)
        {
            return ty.clone();
        }
        ResolvedType::Unknown
    }

    fn compile_let_with_try(
        &self,
        pattern: &ResolvedPattern,
        inner_expression: &ResolvedExpression,
    ) -> ArenaVec<'a, Statement<'a>> {
        if let ResolvedExpressionKind::MethodCall {
            receiver,
            method_name,
            args,
            ..
        } = &inner_expression.kind
            && method_name == "map_err"
            && let [error_closure] = args.as_slice()
        {
            return self.compile_try_with_map_err(pattern, receiver, error_closure);
        }
        self.compile_simple_try(pattern, inner_expression)
    }

    fn compile_try_with_map_err(
        &self,
        pattern: &ResolvedPattern,
        base_expression: &ResolvedExpression,
        error_closure: &ResolvedExpression,
    ) -> ArenaVec<'a, Statement<'a>> {
        let mapped_error = if let ResolvedExpressionKind::Closure { body, .. } = &error_closure.kind
        {
            self.compile_expr(body)
        } else {
            self.compile_expr(error_closure)
        };
        if let ResolvedExpressionKind::MethodCall {
            receiver,
            method_name,
            ..
        } = &base_expression.kind
            && method_name == "parse"
        {
            return self.compile_parse_with_error(pattern, receiver, mapped_error);
        }
        self.compile_result_try_with_mapped_error(pattern, base_expression, mapped_error)
    }

    fn compile_parse_with_error(
        &self,
        pattern: &ResolvedPattern,
        string_expression: &ResolvedExpression,
        mapped_error: Expression<'a>,
    ) -> ArenaVec<'a, Statement<'a>> {
        let variable_name = self.pattern_to_ident(pattern);
        let declaration = self.variable_statement(
            Self::variable_kind(pattern),
            self.compile_pattern(pattern),
            Some(Expression::new_call_expression(
                SPAN,
                Expression::new_identifier(SPAN, "Number", self),
                None,
                [Argument::from(self.compile_expr(string_expression))],
                false,
                self,
            )),
        );
        let check = Statement::new_if_statement(
            SPAN,
            Expression::new_call_expression(
                SPAN,
                self.static_member(Expression::new_identifier(SPAN, "Number", self), "isNaN"),
                None,
                [Argument::from(Expression::new_identifier(
                    SPAN,
                    variable_name,
                    self,
                ))],
                false,
                self,
            ),
            Statement::new_return_statement(SPAN, Some(self.make_error_result(mapped_error)), self),
            None,
            self,
        );
        ArenaVec::from_array_in([declaration, check], self)
    }

    fn compile_result_try_with_mapped_error(
        &self,
        pattern: &ResolvedPattern,
        base_expression: &ResolvedExpression,
        mapped_error: Expression<'a>,
    ) -> ArenaVec<'a, Statement<'a>> {
        let temporary_name = Ident::from("__res");
        let declaration = self.variable_statement(
            VariableDeclarationKind::Const,
            BindingPattern::new_binding_identifier(SPAN, temporary_name, self),
            Some(self.compile_expr(base_expression)),
        );
        let check = self.failed_result_check(temporary_name, self.make_error_result(mapped_error));
        let value = self.variable_statement(
            Self::variable_kind(pattern),
            self.compile_pattern(pattern),
            Some(self.static_member(
                Expression::new_identifier(SPAN, temporary_name, self),
                "value",
            )),
        );
        ArenaVec::from_array_in([declaration, check, value], self)
    }

    fn compile_simple_try(
        &self,
        pattern: &ResolvedPattern,
        inner_expression: &ResolvedExpression,
    ) -> ArenaVec<'a, Statement<'a>> {
        let try_name = self.unique_try();
        let temporary_name = Ident::from_str_in(&try_name, self);
        let declaration = self.variable_statement(
            VariableDeclarationKind::Const,
            BindingPattern::new_binding_identifier(SPAN, temporary_name, self),
            Some(self.compile_expr(inner_expression)),
        );
        let check = self.failed_result_check(
            temporary_name,
            Expression::new_identifier(SPAN, temporary_name, self),
        );
        let value = self.variable_statement(
            Self::variable_kind(pattern),
            self.compile_pattern(pattern),
            Some(self.static_member(
                Expression::new_identifier(SPAN, temporary_name, self),
                "value",
            )),
        );
        ArenaVec::from_array_in([declaration, check, value], self)
    }

    fn failed_result_check(
        &self,
        temporary_name: Ident<'a>,
        return_value: Expression<'a>,
    ) -> Statement<'a> {
        Statement::new_if_statement(
            SPAN,
            Expression::new_unary_expression(
                SPAN,
                UnaryOperator::LogicalNot,
                self.static_member(Expression::new_identifier(SPAN, temporary_name, self), "ok"),
                self,
            ),
            Statement::new_return_statement(SPAN, Some(return_value), self),
            None,
            self,
        )
    }

    pub(crate) fn make_error_result(&self, error: Expression<'a>) -> Expression<'a> {
        self.result_object(false, JsProperty::Error, error)
    }

    pub(crate) fn make_ok_result(&self, value: Expression<'a>) -> Expression<'a> {
        self.result_object(true, JsProperty::Value, value)
    }

    fn result_object(
        &self,
        ok: bool,
        payload_name: JsProperty,
        payload: Expression<'a>,
    ) -> Expression<'a> {
        Expression::new_object_expression(
            SPAN,
            [
                ObjectPropertyKind::new_object_property(
                    SPAN,
                    PropertyKind::Init,
                    PropertyKey::new_static_identifier(SPAN, JsProperty::Ok.as_str(), self),
                    Expression::new_boolean_literal(SPAN, ok, self),
                    false,
                    false,
                    false,
                    self,
                ),
                ObjectPropertyKind::new_object_property(
                    SPAN,
                    PropertyKind::Init,
                    PropertyKey::new_static_identifier(SPAN, payload_name.as_str(), self),
                    payload,
                    false,
                    false,
                    false,
                    self,
                ),
            ],
            self,
        )
    }

    fn pattern_to_ident(&self, pattern: &ResolvedPattern) -> Ident<'a> {
        match pattern {
            ResolvedPattern::Identifier { name, .. } => Ident::from_str_in(name, self),
            _ => Ident::from("__v"),
        }
    }

    pub(crate) fn is_pattern_mutable(pattern: &ResolvedPattern) -> bool {
        match pattern {
            ResolvedPattern::Identifier { is_mut, .. } => *is_mut,
            ResolvedPattern::Tuple(patterns) | ResolvedPattern::Or(patterns) => {
                patterns.iter().any(Self::is_pattern_mutable)
            }
            ResolvedPattern::Struct { fields, .. } => fields
                .iter()
                .any(|(_, field_pattern)| Self::is_pattern_mutable(field_pattern)),
            ResolvedPattern::At { subpattern, .. } => Self::is_pattern_mutable(subpattern),
            _ => false,
        }
    }

    fn compile_if_stmt(
        &self,
        condition: &ResolvedExpression,
        then_block: &ResolvedBlock,
        else_block: Option<&ResolvedBlock>,
    ) -> ArenaVec<'a, Statement<'a>> {
        ArenaVec::from_array_in(
            [Statement::new_if_statement(
                SPAN,
                self.compile_expr(condition),
                Statement::new_block_statement(SPAN, self.compile_block_stmts(then_block), self),
                else_block.map(|block| {
                    Statement::new_block_statement(SPAN, self.compile_block_stmts(block), self)
                }),
                self,
            )],
            self,
        )
    }

    pub(crate) fn compile_block_stmts(&self, block: &ResolvedBlock) -> ArenaVec<'a, Statement<'a>> {
        let mut statements = ArenaVec::new_in(self);
        for statement in &block.statements {
            statements.extend(self.compile_statement(statement));
        }
        if let Some(tail) = &block.tail_expression {
            if tail.resolved_type == ResolvedType::Unit {
                statements.push(Statement::new_expression_statement(
                    SPAN,
                    self.compile_expr(tail),
                    self,
                ));
            } else {
                statements.push(Statement::new_return_statement(
                    SPAN,
                    Some(self.compile_expr(tail)),
                    self,
                ));
            }
        }
        statements
    }

    fn variable_kind(pattern: &ResolvedPattern) -> VariableDeclarationKind {
        if Self::is_pattern_mutable(pattern) {
            VariableDeclarationKind::Let
        } else {
            VariableDeclarationKind::Const
        }
    }

    fn variable_statement(
        &self,
        kind: VariableDeclarationKind,
        pattern: BindingPattern<'a>,
        init: Option<Expression<'a>>,
    ) -> Statement<'a> {
        Statement::new_variable_declaration(
            SPAN,
            kind,
            [VariableDeclarator::new(
                SPAN, pattern, None, init, false, self,
            )],
            false,
            self,
        )
    }

    fn static_member(&self, object: Expression<'a>, property: &'static str) -> Expression<'a> {
        Expression::new_static_member_expression(
            SPAN,
            object,
            IdentifierName::new(SPAN, property, self),
            false,
            self,
        )
    }
}
