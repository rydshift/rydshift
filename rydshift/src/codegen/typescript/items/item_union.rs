//! Union code generation using TypeScript discriminated unions.

use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{SymbolId, SymbolInfo};
use convert_case::{Case, Casing};
use oxc_allocator::{ArenaVec, GetAllocator};
use oxc_ast::ast::{
    BindingIdentifier, Declaration, Ident, PropertyKey, Statement, Str, TSLiteral, TSSignature,
    TSType, TSTypeAnnotation, TSTypeParameter, TSTypeParameterDeclaration,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_union(&self, id: SymbolId) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::Union {
            name,
            fields,
            generics,
            ..
        } = self.module.symbol_table.get(id)?
        else {
            return None;
        };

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

        let mut variant_types = ArenaVec::from_iter_in(
            fields.iter().map(|(field_name, field_type)| {
                let ts_field_name = field_name.to_case(Case::Camel);
                TSType::new_ts_type_literal(
                    SPAN,
                    [
                        TSSignature::new_ts_property_signature(
                            SPAN,
                            false,
                            false,
                            true,
                            PropertyKey::new_static_identifier(SPAN, "tag", self),
                            Some(TSTypeAnnotation::boxed(
                                SPAN,
                                TSType::new_ts_literal_type(
                                    SPAN,
                                    TSLiteral::new_string_literal(
                                        SPAN,
                                        Str::from_str_in(&ts_field_name, self),
                                        None,
                                        self,
                                    ),
                                    self,
                                ),
                                self,
                            )),
                            self,
                        ),
                        TSSignature::new_ts_property_signature(
                            SPAN,
                            false,
                            false,
                            false,
                            PropertyKey::new_static_identifier(SPAN, "value", self),
                            Some(TSTypeAnnotation::boxed(
                                SPAN,
                                type_compiler.compile(field_type),
                                self,
                            )),
                            self,
                        ),
                    ],
                    self,
                )
            }),
            self,
        );
        let union_type = if variant_types.len() == 1 {
            match variant_types.pop() {
                Some(variant_type) => variant_type,
                None => TSType::new_ts_union_type(SPAN, [], self),
            }
        } else {
            TSType::new_ts_union_type(SPAN, variant_types, self)
        };
        let declaration = Declaration::new_ts_type_alias_declaration(
            SPAN,
            BindingIdentifier::new(SPAN, Ident::from_str_in(name, self), self),
            type_parameters,
            union_type,
            false,
            self,
        );

        Some(ArenaVec::from_array_in(
            [Statement::new_export_declaration(SPAN, declaration, self)],
            self,
        ))
    }
}
