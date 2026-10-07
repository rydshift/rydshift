//! Foreign module code generation.

use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::registry::{FunctionType as RegistryFunctionType, SymbolId, SymbolInfo};
use convert_case::{Case, Casing};
use oxc_allocator::{ArenaBox, ArenaVec};
use oxc_ast::ast::{
    Argument, BindingIdentifier, BindingPattern, Declaration, Expression, FormalParameter,
    FormalParameterKind, FormalParameters, FunctionBody, FunctionType, IdentifierName, Statement,
};
use oxc_ast::ast::{Ident, Str};
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    pub(crate) fn generate_foreign_module(
        &self,
        id: SymbolId,
    ) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::ForeignModule { abi, functions } = self.module.symbol_table.get(id)? else {
            return None;
        };
        let is_javascript_passthrough = abi.as_deref() == Some("JavaScript");
        let type_compiler = TypeCompiler::new();
        let mut items = ArenaVec::new_in(self);
        for (function_name, function_id) in functions {
            if let Some(SymbolInfo::Function {
                signature,
                generics,
                ..
            }) = self.module.symbol_table.get(*function_id)
            {
                let generated = if is_javascript_passthrough {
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
        signature: &RegistryFunctionType,
        type_compiler: &TypeCompiler,
    ) -> ArenaVec<'a, Statement<'a>> {
        let mut jsdoc_lines = vec!["@extern JavaScript passthrough function".to_string()];
        self.add_foreign_signature_jsdoc(&mut jsdoc_lines, signature, type_compiler);
        let call_expression = self.build_js_call_expr(name, &signature.param_names);
        let body_statement = if *signature.return_type == crate::registry::ResolvedType::Unit {
            Statement::new_expression_statement(SPAN, call_expression, self)
        } else {
            Statement::new_return_statement(SPAN, Some(call_expression), self)
        };
        ArenaVec::from_array_in(
            [self.export_foreign_function(
                name,
                self.foreign_parameters(&signature.param_names),
                ArenaVec::from_array_in([body_statement], self),
                &jsdoc_lines,
            )],
            self,
        )
    }

    fn build_js_call_expr(&self, name: &str, parameter_names: &[String]) -> Expression<'a> {
        let arguments = ArenaVec::from_iter_in(
            parameter_names.iter().map(|parameter_name| {
                let js_name = if parameter_name.starts_with('_') {
                    parameter_name.clone()
                } else {
                    parameter_name.to_case(Case::Camel)
                };
                Argument::from(Expression::new_identifier(
                    SPAN,
                    Ident::from_str_in(&js_name, self),
                    self,
                ))
            }),
            self,
        );
        let mut parts = name.split('_');
        let first_part = parts.next().unwrap_or(name);
        let mut callee = if name.contains('_') {
            Expression::new_identifier(SPAN, Ident::from_str_in(first_part, self), self)
        } else {
            let global_name = first_part.to_case(Case::Camel);
            Expression::new_identifier(SPAN, Ident::from_str_in(&global_name, self), self)
        };
        for part in parts {
            let property_name = part.to_case(Case::Camel);
            callee = Expression::new_static_member_expression(
                SPAN,
                callee,
                IdentifierName::new(SPAN, Ident::from_str_in(&property_name, self), self),
                false,
                self,
            );
        }
        Expression::new_call_expression(SPAN, callee, None, arguments, false, self)
    }

    fn generate_foreign_stub(
        &self,
        name: &str,
        signature: &RegistryFunctionType,
        generics: &[crate::registry::GenericParamDef],
        abi: Option<&str>,
        type_compiler: &TypeCompiler,
    ) -> ArenaVec<'a, Statement<'a>> {
        let abi_name = abi.unwrap_or("Rust");
        let mut jsdoc_lines = vec![format!(
            "@extern Foreign function from `extern \"{}\"` block",
            abi_name
        )];
        jsdoc_lines.push("@throws {Error} Not implemented - requires FFI bridge".to_string());
        for generic in generics {
            jsdoc_lines.push(format!("@template {}", generic.name));
        }
        self.add_foreign_signature_jsdoc(&mut jsdoc_lines, signature, type_compiler);
        let error_message = format!(
            "Foreign function '{}' from extern \"{}\" block is not implemented. FFI bridge required.",
            name, abi_name
        );
        let error = Expression::new_new_expression(
            SPAN,
            Expression::new_identifier(SPAN, "Error", self),
            None,
            [Argument::from(Expression::new_string_literal(
                SPAN,
                Str::from_str_in(&error_message, self),
                None,
                self,
            ))],
            self,
        );
        ArenaVec::from_array_in(
            [self.export_foreign_function(
                name,
                self.foreign_parameters(&signature.param_names),
                ArenaVec::from_array_in([Statement::new_throw_statement(SPAN, error, self)], self),
                &jsdoc_lines,
            )],
            self,
        )
    }

    fn add_foreign_signature_jsdoc(
        &self,
        lines: &mut Vec<String>,
        signature: &RegistryFunctionType,
        type_compiler: &TypeCompiler,
    ) {
        for (parameter_name, parameter_type) in signature
            .param_names
            .iter()
            .zip(signature.param_types.iter())
        {
            let js_name = if parameter_name.starts_with('_') {
                parameter_name.clone()
            } else {
                parameter_name.to_case(Case::Camel)
            };
            lines.push(format!(
                "@param {{{}}} {}",
                type_compiler.compile(parameter_type),
                js_name
            ));
        }
        lines.push(format!(
            "@returns {{{}}}",
            type_compiler.compile(&signature.return_type)
        ));
    }

    fn foreign_parameters(&self, parameter_names: &[String]) -> ArenaBox<'a, FormalParameters<'a>> {
        FormalParameters::boxed(
            SPAN,
            FormalParameterKind::FormalParameter,
            ArenaVec::from_iter_in(
                parameter_names.iter().map(|parameter_name| {
                    let js_name = if parameter_name.starts_with('_') {
                        parameter_name.clone()
                    } else {
                        parameter_name.to_case(Case::Camel)
                    };
                    FormalParameter::new(
                        SPAN,
                        [],
                        BindingPattern::new_binding_identifier(
                            SPAN,
                            Ident::from_str_in(&js_name, self),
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
            ),
            None,
            self,
        )
    }

    fn export_foreign_function(
        &self,
        name: &str,
        parameters: ArenaBox<'a, FormalParameters<'a>>,
        statements: ArenaVec<'a, Statement<'a>>,
        jsdoc_lines: &[String],
    ) -> Statement<'a> {
        let declaration = Declaration::new_function_declaration(
            SPAN,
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
            parameters,
            None,
            Some(FunctionBody::boxed(SPAN, [], statements, self)),
            self,
        );
        Statement::new_export_declaration(self.jsdoc(jsdoc_lines), declaration, self)
    }
}
