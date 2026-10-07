use super::TsCodegen;
use crate::codegen::typescript::shim_tracker::ShimType;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{ResolvedType, SymbolInfo};
use convert_case::{Case, Casing};
use oxc_allocator::{ArenaVec, GetAllocator};
use oxc_ast::ast::{
    BindingIdentifier, BindingPattern, Declaration, FormalParameter, FormalParameterKind,
    FormalParameters, FunctionBody, FunctionType, Ident, Statement, TSType, TSTypeAnnotation,
    TSTypeName, TSTypeParameter, TSTypeParameterDeclaration, TSTypeParameterInstantiation,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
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

        let type_compiler = TypeCompiler::with_generics_and_shim_tracker(
            self.allocator(),
            generics,
            self.shim_tracker(),
        );
        let has_add_bound = |bounds: &[ResolvedType]| -> bool {
            bounds.iter().any(|bound| match bound {
                ResolvedType::Named(named) => named.name == "Add",
                ResolvedType::Generic(generic) => generic.base.name == "Add",
                _ => false,
            })
        };
        let generic_parameters = ArenaVec::from_iter_in(
            generics
                .iter()
                .filter(|generic| {
                    has_add_bound(&generic.bounds)
                        || !TypeCompiler::has_arithmetic_bounds(&generic.bounds)
                })
                .map(|generic| {
                    TSTypeParameter::new(
                        SPAN,
                        BindingIdentifier::new(SPAN, Ident::from_str_in(&generic.name, self), self),
                        if has_add_bound(&generic.bounds) {
                            None
                        } else {
                            type_compiler.compile_trait_bounds(&generic.bounds)
                        },
                        None,
                        false,
                        false,
                        false,
                        self,
                    )
                }),
            self,
        );
        let type_parameters = if generic_parameters.is_empty() {
            None
        } else {
            Some(TSTypeParameterDeclaration::boxed(
                SPAN,
                generic_parameters,
                self,
            ))
        };

        let mut parameters = ArenaVec::from_iter_in(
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
        );
        for generic in generics {
            if has_add_bound(&generic.bounds) {
                self.shim_tracker().mark_used(ShimType::Add);
                let implementation_name = format!("{}Impl", generic.name.to_case(Case::Camel));
                let generic_type = TSType::new_ts_type_reference(
                    SPAN,
                    TSTypeName::new_identifier_reference(
                        SPAN,
                        Ident::from_str_in(&generic.name, self),
                        self,
                    ),
                    None,
                    self,
                );
                let add_type = TSType::new_ts_type_reference(
                    SPAN,
                    TSTypeName::new_identifier_reference(SPAN, "Add", self),
                    Some(TSTypeParameterInstantiation::boxed(
                        SPAN,
                        [generic_type],
                        self,
                    )),
                    self,
                );
                parameters.push(FormalParameter::new(
                    SPAN,
                    [],
                    BindingPattern::new_binding_identifier(
                        SPAN,
                        Ident::from_str_in(&implementation_name, self),
                        self,
                    ),
                    Some(TSTypeAnnotation::boxed(SPAN, add_type, self)),
                    None,
                    false,
                    None,
                    false,
                    false,
                    self,
                ));
            }
        }

        let mut body_statements = self.compile_block(body);
        let mut destructuring_statements =
            self.generate_destructuring_statements(&signature.param_names, param_patterns);
        if !destructuring_statements.is_empty() {
            destructuring_statements.extend(body_statements);
            body_statements = destructuring_statements;
        }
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
            *is_async,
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
            Some(FunctionBody::boxed(SPAN, [], body_statements, self)),
            self,
        );

        Some(ArenaVec::from_array_in(
            [Statement::new_export_declaration(SPAN, declaration, self)],
            self,
        ))
    }
}
