//! Statement code generation from the resolved semantic representation.

use crate::codegen::Codegen;
use crate::codegen::shared::JsProperty;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{ResolvedType, SymbolInfo};
use crate::semantic::{
    ResolvedBlock, ResolvedExpression, ResolvedExpressionKind, ResolvedItem, ResolvedPattern,
    ResolvedStatement,
};
use convert_case::{Case, Casing};
use oxc_allocator::{ArenaVec, GetAllocator};
use oxc_ast::ast::{
    Argument, BindingIdentifier, BindingPattern, Expression, FormalParameter, FormalParameterKind,
    FormalParameters, FunctionBody, FunctionType, Ident, IdentifierName, ObjectPropertyKind,
    PropertyKey, PropertyKind, Statement, TSTypeAnnotation, TSTypeParameter,
    TSTypeParameterDeclaration, UnaryOperator, VariableDeclarationKind, VariableDeclarator,
};
use oxc_span::SPAN;

use super::TsCodegen;

impl<'a> TsCodegen<'a> {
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
                    ArenaVec::from_iter_in(
                        [Statement::new_return_statement(
                            SPAN,
                            inner.as_ref().map(|inner| self.compile_expr(inner)),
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
                    ArenaVec::from_iter_in(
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

        let type_compiler = TypeCompiler::with_generics_and_shim_tracker(
            self.allocator(),
            generics,
            self.shim_tracker(),
        );
        let type_parameters = {
            let parameters = ArenaVec::from_iter_in(
                generics
                    .iter()
                    .filter(|generic| !TypeCompiler::has_arithmetic_bounds(&generic.bounds))
                    .map(|generic| {
                        TSTypeParameter::new(
                            SPAN,
                            BindingIdentifier::new(
                                SPAN,
                                Ident::from_str_in(&generic.name, self),
                                self,
                            ),
                            type_compiler.compile_trait_bounds(&generic.bounds),
                            None,
                            false,
                            false,
                            false,
                            self,
                        )
                    }),
                self,
            );
            if parameters.is_empty() {
                None
            } else {
                Some(TSTypeParameterDeclaration::boxed(SPAN, parameters, self))
            }
        };

        let parameters = ArenaVec::from_iter_in(
            signature
                .param_names
                .iter()
                .zip(&signature.param_types)
                .map(|(param_name, param_type)| {
                    let ts_name = if param_name.starts_with('_') {
                        param_name.clone()
                    } else {
                        param_name.to_case(Case::Camel)
                    };
                    FormalParameter::new(
                        SPAN,
                        [],
                        BindingPattern::new_binding_identifier(
                            SPAN,
                            Ident::from_str_in(&ts_name, self),
                            self,
                        ),
                        Some(TSTypeAnnotation::boxed(
                            SPAN,
                            type_compiler.compile(param_type),
                            self,
                        )),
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
        let function_name = name.to_case(Case::Camel);
        ArenaVec::from_iter_in(
            [Statement::new_function_declaration(
                SPAN,
                FunctionType::FunctionDeclaration,
                Some(BindingIdentifier::new(
                    SPAN,
                    Ident::from_str_in(&function_name, self),
                    self,
                )),
                false,
                false,
                false,
                type_parameters,
                None,
                FormalParameters::boxed(
                    SPAN,
                    FormalParameterKind::FormalParameter,
                    parameters,
                    None,
                    self,
                ),
                Some(TSTypeAnnotation::boxed(
                    SPAN,
                    type_compiler.compile(&signature.return_type),
                    self,
                )),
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
        if initializer.is_none() {
            match pattern {
                ResolvedPattern::Wildcard => return ArenaVec::new_in(self),
                ResolvedPattern::Identifier { name, .. } if name.starts_with('_') => {
                    return ArenaVec::new_in(self);
                }
                _ => {}
            }
        }

        if let Some(initializer) = initializer
            && let ResolvedExpressionKind::Try(inner) = &initializer.kind
        {
            return self.compile_let_with_try(pattern, inner);
        }

        let declared_type = self.get_variable_type_from_pattern(pattern);
        let initializer = initializer.map(|expression| match &expression.kind {
            ResolvedExpressionKind::StdTypeConstructor {
                type_name,
                method_name,
                args,
            } => self.compile_std_type_constructor(type_name, method_name, args, &declared_type),
            ResolvedExpressionKind::MethodCall {
                receiver,
                method_name,
                ..
            } if method_name == "collect" => {
                if let ResolvedExpressionKind::Range {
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
            }
            _ => self.compile_expr(expression),
        });

        ArenaVec::from_iter_in(
            [self.variable_declaration_statement(
                pattern,
                self.compile_pattern(pattern),
                initializer,
            )],
            self,
        )
    }

    fn variable_declaration_statement(
        &self,
        source_pattern: &ResolvedPattern,
        pattern: BindingPattern<'a>,
        initializer: Option<Expression<'a>>,
    ) -> Statement<'a> {
        let kind = if Self::is_pattern_mutable(source_pattern) {
            VariableDeclarationKind::Let
        } else {
            VariableDeclarationKind::Const
        };
        Statement::new_variable_declaration(
            SPAN,
            kind,
            [VariableDeclarator::new(
                SPAN,
                pattern,
                self.pattern_type_annotation(source_pattern),
                initializer,
                false,
                self,
            )],
            false,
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
        let variable_declaration = self.variable_declaration_statement(
            pattern,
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
        let variable_name = self.pattern_to_ident(pattern);
        let invalid_number = Expression::new_call_expression(
            SPAN,
            Expression::new_static_member_expression(
                SPAN,
                Expression::new_identifier(SPAN, "Number", self),
                IdentifierName::new(SPAN, "isNaN", self),
                false,
                self,
            ),
            None,
            [Argument::new_identifier(SPAN, variable_name, self)],
            false,
            self,
        );
        let check = Statement::new_if_statement(
            SPAN,
            invalid_number,
            Statement::new_return_statement(SPAN, Some(self.make_error_result(mapped_error)), self),
            None,
            self,
        );
        ArenaVec::from_iter_in([variable_declaration, check], self)
    }

    fn compile_result_try_with_mapped_error(
        &self,
        pattern: &ResolvedPattern,
        base_expression: &ResolvedExpression,
        mapped_error: Expression<'a>,
    ) -> ArenaVec<'a, Statement<'a>> {
        let temporary = Ident::from("__res");
        let declaration = self.temporary_declaration(temporary, self.compile_expr(base_expression));
        let check = Statement::new_if_statement(
            SPAN,
            self.failed_result_expression(temporary),
            Statement::new_return_statement(SPAN, Some(self.make_error_result(mapped_error)), self),
            None,
            self,
        );
        let value = self.result_field_expression(temporary, JsProperty::Value);
        let value_declaration = self.variable_declaration_statement(
            pattern,
            self.compile_pattern(pattern),
            Some(value),
        );
        ArenaVec::from_iter_in([declaration, check, value_declaration], self)
    }

    fn compile_simple_try(
        &self,
        pattern: &ResolvedPattern,
        inner_expression: &ResolvedExpression,
    ) -> ArenaVec<'a, Statement<'a>> {
        let try_name = self.unique_try();
        let temporary = Ident::from_str_in(&try_name, self);
        let declaration =
            self.temporary_declaration(temporary, self.compile_expr(inner_expression));
        let check = Statement::new_if_statement(
            SPAN,
            self.failed_result_expression(temporary),
            Statement::new_return_statement(
                SPAN,
                Some(Expression::new_identifier(SPAN, temporary, self)),
                self,
            ),
            None,
            self,
        );
        let value_declaration = self.variable_declaration_statement(
            pattern,
            self.compile_pattern(pattern),
            Some(self.result_field_expression(temporary, JsProperty::Value)),
        );
        ArenaVec::from_iter_in([declaration, check, value_declaration], self)
    }

    fn temporary_declaration(&self, name: Ident<'a>, initializer: Expression<'a>) -> Statement<'a> {
        Statement::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Const,
            [VariableDeclarator::new(
                SPAN,
                BindingPattern::new_binding_identifier(SPAN, name, self),
                None,
                Some(initializer),
                false,
                self,
            )],
            false,
            self,
        )
    }

    fn failed_result_expression(&self, name: Ident<'a>) -> Expression<'a> {
        Expression::new_unary_expression(
            SPAN,
            UnaryOperator::LogicalNot,
            self.result_field_expression(name, JsProperty::Ok),
            self,
        )
    }

    fn result_field_expression(&self, name: Ident<'a>, field: JsProperty) -> Expression<'a> {
        Expression::new_static_member_expression(
            SPAN,
            Expression::new_identifier(SPAN, name, self),
            IdentifierName::new(SPAN, field.as_str(), self),
            false,
            self,
        )
    }

    pub(crate) fn make_error_result(&self, error: Expression<'a>) -> Expression<'a> {
        self.make_result_object(false, JsProperty::Error, error)
    }

    pub(crate) fn make_ok_result(&self, value: Expression<'a>) -> Expression<'a> {
        self.make_result_object(true, JsProperty::Value, value)
    }

    fn make_result_object(
        &self,
        ok: bool,
        value_key: JsProperty,
        value: Expression<'a>,
    ) -> Expression<'a> {
        let object = Expression::new_object_expression(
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
                    PropertyKey::new_static_identifier(SPAN, value_key.as_str(), self),
                    value,
                    false,
                    false,
                    false,
                    self,
                ),
            ],
            self,
        );
        self.as_const(object)
    }

    pub(crate) fn pattern_to_ident(&self, pattern: &ResolvedPattern) -> Ident<'a> {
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
                .any(|(_, pattern)| Self::is_pattern_mutable(pattern)),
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
        if let ResolvedExpressionKind::Literal(crate::semantic::ResolvedLiteral::Bool(value)) =
            &condition.kind
        {
            return if *value {
                self.compile_block_stmts(then_block)
            } else if let Some(else_block) = else_block {
                self.compile_block_stmts(else_block)
            } else {
                ArenaVec::new_in(self)
            };
        }

        let consequent =
            Statement::new_block_statement(SPAN, self.compile_block_stmts(then_block), self);
        let alternate = else_block.map(|else_block| {
            Statement::new_block_statement(SPAN, self.compile_block_stmts(else_block), self)
        });
        ArenaVec::from_iter_in(
            [Statement::new_if_statement(
                SPAN,
                self.compile_expr(condition),
                consequent,
                alternate,
                self,
            )],
            self,
        )
    }

    pub(crate) fn compile_block_stmts(&self, block: &ResolvedBlock) -> ArenaVec<'a, Statement<'a>> {
        let mut statements = ArenaVec::from_iter_in(
            block
                .statements
                .iter()
                .flat_map(|statement| self.compile_statement(statement)),
            self,
        );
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
}
