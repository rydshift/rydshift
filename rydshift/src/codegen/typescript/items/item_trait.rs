use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::SymbolInfo;
use convert_case::{Case, Casing};
use oxc_allocator::{ArenaVec, GetAllocator};
use oxc_ast::ast::{
    BindingIdentifier, BindingPattern, Declaration, FormalParameter, FormalParameterKind,
    FormalParameters, Ident, PropertyKey, Statement, TSInterfaceBody, TSMethodSignatureKind,
    TSSignature, TSType, TSTypeAnnotation, TSTypeParameter, TSTypeParameterDeclaration,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_trait(
        &self,
        id: crate::registry::SymbolId,
    ) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::Trait {
            name,
            generics,
            associated_types,
            method_signatures,
            ..
        } = self.module.symbol_table.get(id)?
        else {
            return None;
        };

        let type_compiler = TypeCompiler::with_associated_types(self.allocator(), associated_types);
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

        let mut body = ArenaVec::from_iter_in(
            associated_types.iter().map(|associated_type_name| {
                TSSignature::new_ts_property_signature(
                    SPAN,
                    false,
                    true,
                    true,
                    PropertyKey::new_static_identifier(
                        SPAN,
                        Ident::from_str_in(associated_type_name, self),
                        self,
                    ),
                    Some(TSTypeAnnotation::boxed(
                        SPAN,
                        TSType::new_ts_unknown_keyword(SPAN, self),
                        self,
                    )),
                    self,
                )
            }),
            self,
        );
        body.extend(method_signatures.iter().map(|(method_name, signature)| {
            let ts_method_name = method_name.to_case(Case::Camel);
            let parameters = ArenaVec::from_iter_in(
                signature
                    .param_names
                    .iter()
                    .zip(signature.param_types.iter())
                    .filter(|(param_name, _)| *param_name != "self")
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
            TSSignature::new_ts_method_signature(
                SPAN,
                PropertyKey::new_static_identifier(
                    SPAN,
                    Ident::from_str_in(&ts_method_name, self),
                    self,
                ),
                false,
                false,
                TSMethodSignatureKind::Method,
                None,
                None,
                FormalParameters::boxed(
                    SPAN,
                    FormalParameterKind::Signature,
                    parameters,
                    None,
                    self,
                ),
                Some(TSTypeAnnotation::boxed(
                    SPAN,
                    type_compiler.compile(&signature.return_type),
                    self,
                )),
                self,
            )
        }));
        let declaration = Declaration::new_ts_interface_declaration(
            SPAN,
            BindingIdentifier::new(SPAN, Ident::from_str_in(name, self), self),
            type_parameters,
            [],
            TSInterfaceBody::boxed(SPAN, body, self),
            false,
            self,
        );

        Some(ArenaVec::from_array_in(
            [Statement::new_export_declaration(SPAN, declaration, self)],
            self,
        ))
    }
}
