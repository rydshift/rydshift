use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::semantic::{EnumVariant, SymbolInfo};
use swc_common::{DUMMY_SP, SyntaxContext};
use swc_ecma_ast::{
    Decl, ExportDecl, Ident, ModuleDecl, ModuleItem, TsPropertySignature, TsTypeAnn, TsTypeParam,
    TsTypeParamDecl,
};

impl<'a, 'id> TsCodegen<'a, 'id> {
    pub(crate) fn generate_enum(&self, id: crate::semantic::SymbolId) -> Option<Vec<ModuleItem>> {
        let info = self.module.symbol_table.get(id)?;
        match info {
            SymbolInfo::Enum {
                name,
                variants,
                generics,
                inherent_methods: _,
                implemented_traits: _,
            } => {
                let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());

                // Generate type parameters from generics with constraints from bounds
                let type_params = if generics.is_empty() {
                    None
                } else {
                    let params: Vec<TsTypeParam> = generics
                        .iter()
                        .map(|g| TsTypeParam {
                            span: DUMMY_SP,
                            name: Ident::new(
                                g.name.clone().into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ),
                            is_in: false,
                            is_out: false,
                            is_const: false,
                            constraint: type_compiler.compile_trait_bounds(&g.bounds),
                            default: None,
                        })
                        .collect();
                    Some(Box::new(TsTypeParamDecl {
                        span: DUMMY_SP,
                        params,
                    }))
                };
                // For Rust enums, generate TypeScript type alias with union
                // For simple enums (unit variants), use string literal union
                // For complex enums, use discriminated union

                let has_data = variants.iter().any(|(_, variant)| match variant {
                    EnumVariant::Unit => false,
                    EnumVariant::Tuple(fields) => !fields.is_empty(),
                    EnumVariant::Struct(fields) => !fields.is_empty(),
                });

                if has_data {
                    // Generate discriminated union type
                    // type EnumName = { tag: "Variant1" } | { tag: "Variant2", 0: number } | ...
                    let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
                    let variant_types: Vec<swc_ecma_ast::TsType> = variants
                        .iter()
                        .map(|(variant_name, variant)| {
                            // Create object type with tag and fields
                            let mut members: Vec<swc_ecma_ast::TsTypeElement> = vec![
                                // tag: "VariantName"
                                swc_ecma_ast::TsTypeElement::TsPropertySignature(
                                    TsPropertySignature {
                                        span: DUMMY_SP,
                                        readonly: true,
                                        key: Box::new(swc_ecma_ast::Expr::Ident(Ident::new(
                                            "tag".into(),
                                            DUMMY_SP,
                                            SyntaxContext::empty(),
                                        ))),
                                        computed: false,
                                        optional: false,
                                        type_ann: Some(Box::new(TsTypeAnn {
                                            span: DUMMY_SP,
                                            type_ann: Box::new(swc_ecma_ast::TsType::TsLitType(
                                                swc_ecma_ast::TsLitType {
                                                    span: DUMMY_SP,
                                                    lit: swc_ecma_ast::TsLit::Str(
                                                        swc_ecma_ast::Str {
                                                            span: DUMMY_SP,
                                                            value: variant_name.clone().into(),
                                                            raw: None,
                                                        },
                                                    ),
                                                },
                                            )),
                                        })),
                                    },
                                ),
                            ];

                            // Add variant data fields
                            match variant {
                                EnumVariant::Unit => {}
                                EnumVariant::Tuple(fields) => {
                                    for (idx, field_type) in fields.iter().enumerate() {
                                        members.push(
                                            swc_ecma_ast::TsTypeElement::TsPropertySignature(
                                                TsPropertySignature {
                                                    span: DUMMY_SP,
                                                    readonly: false,
                                                    key: Box::new(swc_ecma_ast::Expr::Lit(
                                                        swc_ecma_ast::Lit::Num(
                                                            swc_ecma_ast::Number {
                                                                span: DUMMY_SP,
                                                                value: idx as f64,
                                                                raw: None,
                                                            },
                                                        ),
                                                    )),
                                                    computed: false,
                                                    optional: false,
                                                    type_ann: Some(Box::new(TsTypeAnn {
                                                        span: DUMMY_SP,
                                                        type_ann: Box::new(
                                                            type_compiler.compile(field_type),
                                                        ),
                                                    })),
                                                },
                                            ),
                                        );
                                    }
                                }
                                EnumVariant::Struct(fields) => {
                                    for (field_name, field_type) in fields {
                                        members.push(
                                            swc_ecma_ast::TsTypeElement::TsPropertySignature(
                                                TsPropertySignature {
                                                    span: DUMMY_SP,
                                                    readonly: false,
                                                    key: Box::new(swc_ecma_ast::Expr::Ident(
                                                        Ident::new(
                                                            field_name.clone().into(),
                                                            DUMMY_SP,
                                                            SyntaxContext::empty(),
                                                        ),
                                                    )),
                                                    computed: false,
                                                    optional: false,
                                                    type_ann: Some(Box::new(TsTypeAnn {
                                                        span: DUMMY_SP,
                                                        type_ann: Box::new(
                                                            type_compiler.compile(field_type),
                                                        ),
                                                    })),
                                                },
                                            ),
                                        );
                                    }
                                }
                            }

                            swc_ecma_ast::TsType::TsTypeLit(swc_ecma_ast::TsTypeLit {
                                span: DUMMY_SP,
                                members,
                            })
                        })
                        .collect();

                    let union_type = if variant_types.len() == 1 {
                        variant_types.into_iter().next().unwrap()
                    } else {
                        swc_ecma_ast::TsType::TsUnionOrIntersectionType(
                            swc_ecma_ast::TsUnionOrIntersectionType::TsUnionType(
                                swc_ecma_ast::TsUnionType {
                                    span: DUMMY_SP,
                                    types: variant_types.into_iter().map(Box::new).collect(),
                                },
                            ),
                        )
                    };

                    let enum_name = name.clone();
                    let ident = Ident::new(enum_name.into(), DUMMY_SP, SyntaxContext::empty());

                    let type_alias = swc_ecma_ast::TsTypeAliasDecl {
                        span: DUMMY_SP,
                        declare: false,
                        id: ident,
                        type_params: type_params.clone(),
                        type_ann: Box::new(union_type),
                    };

                    Some(vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
                        ExportDecl {
                            span: DUMMY_SP,
                            decl: Decl::TsTypeAlias(Box::new(type_alias)),
                        },
                    ))])
                } else {
                    // Simple enum - generate string literal union
                    let variant_types: Vec<swc_ecma_ast::TsType> = variants
                        .keys()
                        .map(|variant_name| {
                            swc_ecma_ast::TsType::TsLitType(swc_ecma_ast::TsLitType {
                                span: DUMMY_SP,
                                lit: swc_ecma_ast::TsLit::Str(swc_ecma_ast::Str {
                                    span: DUMMY_SP,
                                    value: variant_name.clone().into(),
                                    raw: None,
                                }),
                            })
                        })
                        .collect();

                    let union_type = if variant_types.len() == 1 {
                        variant_types.into_iter().next().unwrap()
                    } else {
                        swc_ecma_ast::TsType::TsUnionOrIntersectionType(
                            swc_ecma_ast::TsUnionOrIntersectionType::TsUnionType(
                                swc_ecma_ast::TsUnionType {
                                    span: DUMMY_SP,
                                    types: variant_types.into_iter().map(Box::new).collect(),
                                },
                            ),
                        )
                    };

                    let enum_name = name.clone();
                    let ident = Ident::new(enum_name.into(), DUMMY_SP, SyntaxContext::empty());

                    let type_alias = swc_ecma_ast::TsTypeAliasDecl {
                        span: DUMMY_SP,
                        declare: false,
                        id: ident,
                        type_params,
                        type_ann: Box::new(union_type),
                    };

                    Some(vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
                        ExportDecl {
                            span: DUMMY_SP,
                            decl: Decl::TsTypeAlias(Box::new(type_alias)),
                        },
                    ))])
                }
            }
            _ => None,
        }
    }
}
