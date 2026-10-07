use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{EnumVariant, SymbolInfo};
use oxc_allocator::{ArenaVec, GetAllocator};
use oxc_ast::ast::{
    BindingIdentifier, Declaration, Ident, NumberBase, PropertyKey, Statement, Str, TSLiteral,
    TSSignature, TSType, TSTypeAnnotation, TSTypeParameter, TSTypeParameterDeclaration,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_enum(
        &self,
        id: crate::registry::SymbolId,
    ) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::Enum {
            name,
            variants,
            generics,
            inherent_methods: _,
            implemented_traits: _,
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
        let has_data = variants.values().any(|variant| match variant {
            EnumVariant::Unit => false,
            EnumVariant::Tuple(fields) => !fields.is_empty(),
            EnumVariant::Struct(fields) => !fields.is_empty(),
        });

        let mut variant_types = if has_data {
            ArenaVec::from_iter_in(
                variants.iter().map(|(variant_name, variant)| {
                    let mut members = ArenaVec::from_array_in(
                        [TSSignature::new_ts_property_signature(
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
                                        Str::from_str_in(variant_name, self),
                                        None,
                                        self,
                                    ),
                                    self,
                                ),
                                self,
                            )),
                            self,
                        )],
                        self,
                    );
                    match variant {
                        EnumVariant::Unit => {}
                        EnumVariant::Tuple(fields) => {
                            for (index, field_type) in fields.iter().enumerate() {
                                let index_name = index.to_string();
                                let key = match index_name.parse::<f64>() {
                                    Ok(index_value) => PropertyKey::new_numeric_literal(
                                        SPAN,
                                        index_value,
                                        None,
                                        NumberBase::Decimal,
                                        self,
                                    ),
                                    Err(_) => PropertyKey::new_string_literal(
                                        SPAN,
                                        Str::from_str_in(&index_name, self),
                                        None,
                                        self,
                                    ),
                                };
                                members.push(TSSignature::new_ts_property_signature(
                                    SPAN,
                                    false,
                                    false,
                                    false,
                                    key,
                                    Some(TSTypeAnnotation::boxed(
                                        SPAN,
                                        type_compiler.compile(field_type),
                                        self,
                                    )),
                                    self,
                                ));
                            }
                        }
                        EnumVariant::Struct(fields) => {
                            for (field_name, field_type) in fields {
                                members.push(TSSignature::new_ts_property_signature(
                                    SPAN,
                                    false,
                                    false,
                                    false,
                                    PropertyKey::new_static_identifier(
                                        SPAN,
                                        Ident::from_str_in(field_name, self),
                                        self,
                                    ),
                                    Some(TSTypeAnnotation::boxed(
                                        SPAN,
                                        type_compiler.compile(field_type),
                                        self,
                                    )),
                                    self,
                                ));
                            }
                        }
                    }
                    TSType::new_ts_type_literal(SPAN, members, self)
                }),
                self,
            )
        } else {
            ArenaVec::from_iter_in(
                variants.keys().map(|variant_name| {
                    TSType::new_ts_literal_type(
                        SPAN,
                        TSLiteral::new_string_literal(
                            SPAN,
                            Str::from_str_in(variant_name, self),
                            None,
                            self,
                        ),
                        self,
                    )
                }),
                self,
            )
        };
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
