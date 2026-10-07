//! Foreign module code generation.

use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{SymbolId, SymbolInfo};
use convert_case::{Case, Casing};
use oxc_allocator::{ArenaVec, GetAllocator};
use oxc_ast::ast::{
    Argument, BindingIdentifier, BindingPattern, Declaration, Expression, FormalParameter,
    FormalParameterKind, FormalParameters, FunctionBody, FunctionType, Ident, IdentifierName,
    Statement, Str, TSTypeAnnotation, TSTypeParameter, TSTypeParameterDeclaration,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_foreign_module(
        &self,
        id: SymbolId,
    ) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::ForeignModule { abi, functions } = self.module.symbol_table.get(id)? else {
            return None;
        };
        if functions.is_empty() {
            return None;
        }

        let is_js_passthrough = abi.as_deref() == Some("JavaScript");
        let mut items = ArenaVec::new_in(self);
        let type_compiler = TypeCompiler::new(self.allocator());
        for (function_name, function_id) in functions {
            if let Some(SymbolInfo::Function {
                signature,
                generics,
                ..
            }) = self.module.symbol_table.get(*function_id)
            {
                let generated = if is_js_passthrough {
                    self.generate_js_passthrough(function_name, signature, &type_compiler)
                } else {
                    self.generate_foreign_stub(
                        function_name,
                        signature,
                        generics,
                        abi.as_deref(),
                        &type_compiler,
                    )
                };
                items.extend(generated);
            }
        }

        if items.is_empty() { None } else { Some(items) }
    }

    fn generate_js_passthrough(
        &self,
        name: &str,
        signature: &crate::registry::FunctionType,
        type_compiler: &TypeCompiler<'_, 'a>,
    ) -> ArenaVec<'a, Statement<'a>> {
        let parameters = self.foreign_parameters(signature, type_compiler);
        let call_expression = self.build_js_call_expr(name, &signature.param_names);
        let body_statement = if *signature.return_type == crate::registry::ResolvedType::Unit {
            Statement::new_expression_statement(SPAN, call_expression, self)
        } else {
            Statement::new_return_statement(SPAN, Some(call_expression), self)
        };
        let function_name = name.to_case(Case::Camel);
        let declaration = Declaration::new_function_declaration(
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
            None,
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
            Some(FunctionBody::boxed(SPAN, [], [body_statement], self)),
            self,
        );
        ArenaVec::from_array_in(
            [Statement::new_export_declaration(SPAN, declaration, self)],
            self,
        )
    }

    fn foreign_parameters(
        &self,
        signature: &crate::registry::FunctionType,
        type_compiler: &TypeCompiler<'_, 'a>,
    ) -> ArenaVec<'a, FormalParameter<'a>> {
        ArenaVec::from_iter_in(
            signature
                .param_names
                .iter()
                .zip(signature.param_types.iter())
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
        )
    }

    fn build_js_call_expr(&self, name: &str, param_names: &[String]) -> Expression<'a> {
        let arguments = ArenaVec::from_iter_in(
            param_names.iter().map(|param_name| {
                let ts_name = if param_name.starts_with('_') {
                    param_name.clone()
                } else {
                    param_name.to_case(Case::Camel)
                };
                Argument::new_identifier(SPAN, Ident::from_str_in(&ts_name, self), self)
            }),
            self,
        );

        let mut parts = name.split('_');
        let Some(first_part) = parts.next() else {
            return Expression::new_call_expression(
                SPAN,
                Expression::new_identifier(SPAN, "", self),
                None,
                arguments,
                false,
                self,
            );
        };
        let callee = if let Some(second_part) = parts.next() {
            let mut member = Expression::new_static_member_expression(
                SPAN,
                Expression::new_identifier(SPAN, Ident::from_str_in(first_part, self), self),
                IdentifierName::new(
                    SPAN,
                    Ident::from_str_in(&second_part.to_case(Case::Camel), self),
                    self,
                ),
                false,
                self,
            );
            for part in parts {
                member = Expression::new_static_member_expression(
                    SPAN,
                    member,
                    IdentifierName::new(
                        SPAN,
                        Ident::from_str_in(&part.to_case(Case::Camel), self),
                        self,
                    ),
                    false,
                    self,
                );
            }
            member
        } else {
            let function_name = first_part.to_case(Case::Camel);
            Expression::new_identifier(SPAN, Ident::from_str_in(&function_name, self), self)
        };
        Expression::new_call_expression(SPAN, callee, None, arguments, false, self)
    }

    fn generate_foreign_stub(
        &self,
        name: &str,
        signature: &crate::registry::FunctionType,
        generics: &[crate::registry::GenericParamDef],
        abi: Option<&str>,
        type_compiler: &TypeCompiler<'_, 'a>,
    ) -> ArenaVec<'a, Statement<'a>> {
        let type_parameters = if generics.is_empty() {
            None
        } else {
            Some(TSTypeParameterDeclaration::boxed(
                SPAN,
                ArenaVec::from_iter_in(
                    generics.iter().map(|generic| {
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
                ),
                self,
            ))
        };
        let abi_name = abi.unwrap_or("Rust");
        let error_message = format!(
            "Foreign function '{name}' from extern \"{abi_name}\" block is not implemented. FFI bridge required."
        );
        let error_expression = Expression::new_new_expression(
            SPAN,
            Expression::new_identifier(SPAN, "Error", self),
            None,
            [Argument::new_string_literal(
                SPAN,
                Str::from_str_in(&error_message, self),
                None,
                self,
            )],
            self,
        );
        let function_name = name.to_case(Case::Camel);
        let declaration = Declaration::new_function_declaration(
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
                self.foreign_parameters(signature, type_compiler),
                None,
                self,
            ),
            Some(TSTypeAnnotation::boxed(
                SPAN,
                type_compiler.compile(&signature.return_type),
                self,
            )),
            Some(FunctionBody::boxed(
                SPAN,
                [],
                [Statement::new_throw_statement(SPAN, error_expression, self)],
                self,
            )),
            self,
        );
        ArenaVec::from_array_in(
            [Statement::new_export_declaration(SPAN, declaration, self)],
            self,
        )
    }
}
