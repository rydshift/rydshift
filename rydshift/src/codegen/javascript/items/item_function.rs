use super::JsCodegen;
use crate::codegen::javascript::shim_tracker::ShimType;
use crate::codegen::javascript::types::TypeCompiler;
use crate::registry::{ResolvedType, SymbolInfo};
use convert_case::{Case, Casing};
use oxc_allocator::ArenaVec;
use oxc_ast::ast::Ident;
use oxc_ast::ast::{
    BindingIdentifier, BindingPattern, Declaration, FormalParameter, FormalParameterKind,
    FormalParameters, FunctionBody, FunctionType, Statement,
};
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    pub(crate) fn generate_function(
        &self,
        id: crate::registry::SymbolId,
        body: &crate::semantic::ResolvedBlock,
    ) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::Function {
            name,
            signature,
            generics,
            owner_type: _,
            param_patterns,
            is_async,
        } = self.module.symbol_table.get(id)?
        else {
            return None;
        };
        let has_add_bound = |bounds: &[ResolvedType]| {
            bounds.iter().any(|bound| match bound {
                ResolvedType::Named(named) => named.name == "Add",
                ResolvedType::Generic(generic) => generic.base.name == "Add",
                _ => false,
            })
        };
        let type_compiler =
            TypeCompiler::with_generics_and_shim_tracker(generics, self.shim_tracker());
        let mut jsdoc_lines = Vec::new();
        for generic in generics {
            if has_add_bound(&generic.bounds)
                || !TypeCompiler::has_arithmetic_bounds(&generic.bounds)
            {
                if let Some(constraint) = type_compiler.compile_trait_bounds(&generic.bounds) {
                    jsdoc_lines.push(format!("@template {{{}}} {}", constraint, generic.name));
                } else {
                    jsdoc_lines.push(format!("@template {}", generic.name));
                }
            }
        }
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
            jsdoc_lines.push(format!(
                "@param {{{}}} {}",
                type_compiler.compile(parameter_type),
                js_name
            ));
        }

        let mut parameters = ArenaVec::from_iter_in(
            signature.param_names.iter().map(|parameter_name| {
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
        );
        for generic in generics {
            if has_add_bound(&generic.bounds) {
                self.shim_tracker().mark_used(ShimType::Add);
                let implementation_name = format!("{}Impl", generic.name.to_case(Case::Camel));
                jsdoc_lines.push(format!(
                    "@param {{Add<{}>}} {}",
                    generic.name, implementation_name
                ));
                parameters.push(FormalParameter::new(
                    SPAN,
                    [],
                    BindingPattern::new_binding_identifier(
                        SPAN,
                        Ident::from_str_in(&implementation_name, self),
                        self,
                    ),
                    None,
                    None,
                    false,
                    None,
                    false,
                    false,
                    self,
                ));
            }
        }
        jsdoc_lines.push(format!(
            "@returns {{{}}}",
            type_compiler.compile(&signature.return_type)
        ));

        let compiled_body = self.compile_block(body);
        let destructuring_statements =
            self.generate_destructuring_statements(&signature.param_names, param_patterns);
        let statements = if destructuring_statements.is_empty() {
            compiled_body
        } else {
            let mut combined = destructuring_statements;
            combined.extend(compiled_body);
            combined
        };
        let declaration = Declaration::new_function_declaration(
            SPAN,
            FunctionType::FunctionDeclaration,
            Some(BindingIdentifier::new(
                SPAN,
                Ident::from_str_in(&name.to_case(Case::Camel), self),
                self,
            )),
            false,
            *is_async,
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
            None,
            Some(FunctionBody::boxed(SPAN, [], statements, self)),
            self,
        );
        let span = self.jsdoc(&jsdoc_lines);
        Some(ArenaVec::from_array_in(
            [Statement::new_export_declaration(span, declaration, self)],
            self,
        ))
    }
}
