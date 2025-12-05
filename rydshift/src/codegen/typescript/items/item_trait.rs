use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::semantic::SymbolInfo;
use convert_case::{Case, Casing};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    BindingIdent, Decl, ExportDecl, Ident, ModuleDecl, ModuleItem, TsFnParam, TsInterfaceBody,
    TsInterfaceDecl, TsKeywordType, TsKeywordTypeKind, TsMethodSignature, TsPropertySignature,
    TsTypeAnn, TsTypeElement, TsTypeParam, TsTypeParamDecl,
};

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_trait(&self, id: crate::semantic::SymbolId) -> Option<Vec<ModuleItem>> {
        let info = self.module.symbol_table.get(id)?;
        match info {
            SymbolInfo::Trait {
                name,
                generics,
                associated_types,
                method_signatures,
                ..
            } => {
                let interface_name = name.clone();
                let ident = Ident::new(interface_name.into(), DUMMY_SP, SyntaxContext::empty());
                let type_compiler = TypeCompiler::with_associated_types(associated_types);

                // Generate type parameters from generics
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

                // Generate associated types as optional readonly properties with type `unknown`
                // Optional because implementers (like Vec) may not explicitly declare the type
                let associated_type_props: Vec<TsTypeElement> = associated_types
                    .iter()
                    .map(|assoc_type_name| {
                        TsTypeElement::TsPropertySignature(TsPropertySignature {
                            span: DUMMY_SP,
                            readonly: true,
                            key: Box::new(swc_core::ecma::ast::Expr::Ident(Ident::new(
                                assoc_type_name.clone().into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ))),
                            computed: false,
                            optional: true,
                            type_ann: Some(Box::new(TsTypeAnn {
                                span: DUMMY_SP,
                                type_ann: Box::new(swc_core::ecma::ast::TsType::TsKeywordType(
                                    TsKeywordType {
                                        span: DUMMY_SP,
                                        kind: TsKeywordTypeKind::TsUnknownKeyword,
                                    },
                                )),
                            })),
                        })
                    })
                    .collect();

                // Generate method signatures
                let method_sigs: Vec<TsTypeElement> = method_signatures
                    .iter()
                    .map(|(method_name, signature)| {
                        let ts_method_name = method_name.to_case(Case::Camel);

                        // Generate parameters, skipping 'self' (first param if named "self")
                        let params: Vec<TsFnParam> = signature
                            .param_names
                            .iter()
                            .zip(signature.param_types.iter())
                            .filter(|(name, _)| *name != "self")
                            .map(|(param_name, param_type)| {
                                let ts_name = if param_name.starts_with('_') {
                                    param_name.clone()
                                } else {
                                    param_name.to_case(Case::Camel)
                                };
                                TsFnParam::Ident(BindingIdent {
                                    id: Ident::new(
                                        ts_name.into(),
                                        DUMMY_SP,
                                        SyntaxContext::empty(),
                                    ),
                                    type_ann: Some(Box::new(TsTypeAnn {
                                        span: DUMMY_SP,
                                        type_ann: Box::new(type_compiler.compile(param_type)),
                                    })),
                                })
                            })
                            .collect();

                        // Generate return type
                        let type_ann = Some(Box::new(TsTypeAnn {
                            span: DUMMY_SP,
                            type_ann: Box::new(type_compiler.compile(&signature.return_type)),
                        }));

                        TsTypeElement::TsMethodSignature(TsMethodSignature {
                            span: DUMMY_SP,
                            key: Box::new(swc_core::ecma::ast::Expr::Ident(Ident::new(
                                ts_method_name.into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ))),
                            computed: false,
                            optional: false,
                            params,
                            type_ann,
                            type_params: None, // Method-level generics could be added later
                        })
                    })
                    .collect();

                // Combine associated types and method signatures
                let mut body = associated_type_props;
                body.extend(method_sigs);

                let interface_decl = TsInterfaceDecl {
                    span: DUMMY_SP,
                    id: ident,
                    declare: false,
                    type_params,
                    extends: Vec::new(),
                    body: TsInterfaceBody {
                        span: DUMMY_SP,
                        body,
                    },
                };

                Some(vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
                    ExportDecl {
                        span: DUMMY_SP,
                        decl: Decl::TsInterface(Box::new(interface_decl)),
                    },
                ))])
            }
            _ => None,
        }
    }
}
