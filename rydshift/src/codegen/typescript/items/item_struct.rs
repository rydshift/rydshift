use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::SymbolInfo;
use convert_case::{Case, Casing};
use oxc_allocator::{ArenaVec, GetAllocator};
use oxc_ast::ast::{
    BindingIdentifier, Declaration, Ident, PropertyKey, Statement, TSInterfaceBody,
    TSNamespaceDeclarationBody, TSNamespaceDeclarationKind, TSSignature, TSTypeAnnotation,
    TSTypeParameter, TSTypeParameterDeclaration,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_struct(
        &self,
        id: crate::registry::SymbolId,
    ) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::Struct {
            name,
            fields,
            generics,
            ..
        } = self.module.symbol_table.get(id)?
        else {
            return None;
        };

        if fields.is_empty() {
            let declaration = Declaration::new_ts_namespace_declaration(
                SPAN,
                BindingIdentifier::new(SPAN, Ident::from_str_in(name, self), self),
                TSNamespaceDeclarationBody::new_ts_module_block(SPAN, [], [], self),
                TSNamespaceDeclarationKind::Namespace,
                false,
                self,
            );
            return Some(ArenaVec::from_array_in(
                [Statement::new_export_declaration(SPAN, declaration, self)],
                self,
            ));
        }

        let type_compiler = TypeCompiler::with_shim_tracker(self.allocator(), self.shim_tracker());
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
        let body = ArenaVec::from_iter_in(
            fields.iter().map(|(field_name, field_type)| {
                let ts_name = field_name.to_case(Case::Camel);
                TSSignature::new_ts_property_signature(
                    SPAN,
                    false,
                    false,
                    false,
                    PropertyKey::new_static_identifier(
                        SPAN,
                        Ident::from_str_in(&ts_name, self),
                        self,
                    ),
                    Some(TSTypeAnnotation::boxed(
                        SPAN,
                        type_compiler.compile(field_type),
                        self,
                    )),
                    self,
                )
            }),
            self,
        );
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
