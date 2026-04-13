//! Union code generation - generates TypeScript discriminated unions from Rust unions
//!
//! Rust unions are C-style unions where all fields share the same memory location.
//! We generate a tagged/discriminated union type in TypeScript for type safety:
//!
//! Rust: `union MyUnion { i: i32, f: f32 }`
//! TypeScript:
//! ```typescript
//! export type MyUnion =
//!   | { tag: "i"; value: number }
//!   | { tag: "f"; value: number };
//! ```

use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{SymbolId, SymbolInfo};
use convert_case::{Case, Casing};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    Decl, ExportDecl, Ident, ModuleDecl, ModuleItem, TsPropertySignature, TsTypeAnn, TsTypeParam,
    TsTypeParamDecl,
};

impl<'a> TsCodegen<'a> {
    /// Generate TypeScript for union.
    ///
    /// Converts Rust union to a TypeScript discriminated union type
    /// where each field becomes a variant with `tag` and `value` properties.
    pub(crate) fn generate_union(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        let info = self.module.symbol_table.get(id)?;

        let SymbolInfo::Union {
            name,
            fields,
            generics,
            ..
        } = info
        else {
            return None;
        };

        let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());

        // Generate type parameters from generics with constraints from bounds
        let type_params = if generics.is_empty() {
            None
        } else {
            let params: Vec<TsTypeParam> = generics
                .iter()
                .map(|g| TsTypeParam {
                    span: DUMMY_SP,
                    name: Ident::new(g.name.clone().into(), DUMMY_SP, SyntaxContext::empty()),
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

        // Generate discriminated union: { tag: "field_name"; value: field_type }
        let variant_types: Vec<swc_core::ecma::ast::TsType> = fields
            .iter()
            .map(|(field_name, field_type)| {
                let ts_field_name = field_name.to_case(Case::Camel);

                let members = vec![
                    // tag: "field_name"
                    swc_core::ecma::ast::TsTypeElement::TsPropertySignature(TsPropertySignature {
                        span: DUMMY_SP,
                        readonly: true,
                        key: Box::new(swc_core::ecma::ast::Expr::Ident(Ident::new(
                            "tag".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        computed: false,
                        optional: false,
                        type_ann: Some(Box::new(TsTypeAnn {
                            span: DUMMY_SP,
                            type_ann: Box::new(swc_core::ecma::ast::TsType::TsLitType(
                                swc_core::ecma::ast::TsLitType {
                                    span: DUMMY_SP,
                                    lit: swc_core::ecma::ast::TsLit::Str(
                                        swc_core::ecma::ast::Str {
                                            span: DUMMY_SP,
                                            value: ts_field_name.clone().into(),
                                            raw: None,
                                        },
                                    ),
                                },
                            )),
                        })),
                    }),
                    // value: field_type
                    swc_core::ecma::ast::TsTypeElement::TsPropertySignature(TsPropertySignature {
                        span: DUMMY_SP,
                        readonly: false,
                        key: Box::new(swc_core::ecma::ast::Expr::Ident(Ident::new(
                            "value".into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        computed: false,
                        optional: false,
                        type_ann: Some(Box::new(TsTypeAnn {
                            span: DUMMY_SP,
                            type_ann: Box::new(type_compiler.compile(field_type)),
                        })),
                    }),
                ];

                swc_core::ecma::ast::TsType::TsTypeLit(swc_core::ecma::ast::TsTypeLit {
                    span: DUMMY_SP,
                    members,
                })
            })
            .collect();

        // Create union type
        let union_type = if variant_types.len() == 1 {
            variant_types.into_iter().next().unwrap()
        } else {
            swc_core::ecma::ast::TsType::TsUnionOrIntersectionType(
                swc_core::ecma::ast::TsUnionOrIntersectionType::TsUnionType(
                    swc_core::ecma::ast::TsUnionType {
                        span: DUMMY_SP,
                        types: variant_types.into_iter().map(Box::new).collect(),
                    },
                ),
            )
        };

        let type_alias = swc_core::ecma::ast::TsTypeAliasDecl {
            span: DUMMY_SP,
            declare: false,
            id: Ident::new(name.clone().into(), DUMMY_SP, SyntaxContext::empty()),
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
