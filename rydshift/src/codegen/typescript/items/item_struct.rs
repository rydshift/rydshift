use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::semantic::SymbolInfo;
use convert_case::{Case, Casing};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    Decl, ExportDecl, Ident, ModuleDecl, ModuleItem, TsInterfaceBody, TsInterfaceDecl,
    TsModuleBlock, TsModuleDecl, TsModuleName, TsNamespaceBody, TsPropertySignature, TsTypeAnn,
    TsTypeElement, TsTypeParam, TsTypeParamDecl,
};

impl<'a, 'id> TsCodegen<'a, 'id> {
    pub(crate) fn generate_struct(&self, id: crate::semantic::SymbolId) -> Option<Vec<ModuleItem>> {
        let info = self.module.symbol_table.get(id)?;
        match info {
            SymbolInfo::Struct {
                name,
                fields,
                generics,
                inherent_methods: _,
                implemented_traits: _,
            } => {
                // Unit structs (no fields) become empty namespaces
                // This allows them to have static methods via impl blocks
                if fields.is_empty() {
                    let namespace_decl = TsModuleDecl {
                        span: DUMMY_SP,
                        declare: false,
                        global: false,
                        namespace: true,
                        id: TsModuleName::Ident(Ident::new(
                            name.clone().into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        )),
                        body: Some(TsNamespaceBody::TsModuleBlock(TsModuleBlock {
                            span: DUMMY_SP,
                            body: vec![],
                        })),
                    };

                    return Some(vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
                        ExportDecl {
                            span: DUMMY_SP,
                            decl: Decl::TsModule(Box::new(namespace_decl)),
                        },
                    ))]);
                }

                // Regular structs with fields become interfaces
                let interface_name = name.clone();
                let ident = Ident::new(interface_name.into(), DUMMY_SP, SyntaxContext::empty());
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

                // Generate interface properties for fields
                let body: Vec<TsTypeElement> = fields
                    .iter()
                    .map(|(field_name, field_type)| {
                        let ts_name = field_name.to_case(Case::Camel);
                        TsTypeElement::TsPropertySignature(TsPropertySignature {
                            span: DUMMY_SP,
                            readonly: false,
                            key: Box::new(swc_core::ecma::ast::Expr::Ident(Ident::new(
                                ts_name.into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ))),
                            computed: false,
                            optional: false,
                            type_ann: Some(Box::new(TsTypeAnn {
                                span: DUMMY_SP,
                                type_ann: Box::new(type_compiler.compile(field_type)),
                            })),
                        })
                    })
                    .collect();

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
