use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::SymbolInfo;
use crate::semantic::ResolvedItem;
use convert_case::{Case, Casing};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    Decl, ExportDecl, FnDecl, Function, Ident, ModuleDecl, ModuleItem, Param, Pat, TsModuleBlock,
    TsModuleDecl, TsModuleName, TsNamespaceBody, TsTypeAnn,
};

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_impl(
        &self,
        type_id: crate::registry::SymbolId,
        items: &[ResolvedItem],
    ) -> Option<Vec<ModuleItem>> {
        // Generate a namespace with the type name containing all impl methods
        let type_name = if let Some(info) = self.module.symbol_table.get(type_id) {
            match info {
                SymbolInfo::Struct { name, .. } => name.clone(),
                SymbolInfo::Enum { name, .. } => name.clone(),
                _ => return None,
            }
        } else {
            return None;
        };

        let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
        let mut namespace_items = Vec::new();

        for impl_item in items {
            if let ResolvedItem::Function { id, body } = impl_item
                && let Some(SymbolInfo::Function {
                    name, signature, ..
                }) = self.module.symbol_table.get(*id)
            {
                // Convert to camelCase and escape reserved words
                let func_name = self.escape_reserved_word(&name.to_case(Case::Camel));

                let ident = Ident::new(func_name.into(), DUMMY_SP, SyntaxContext::empty());

                let params: Vec<Param> = signature
                    .param_names
                    .iter()
                    .zip(signature.param_types.iter())
                    .map(|(param_name, param_type)| {
                        let ts_name = param_name.to_case(Case::Camel);
                        Param {
                            span: DUMMY_SP,
                            decorators: Vec::new(),
                            pat: Pat::Ident(swc_core::ecma::ast::BindingIdent {
                                id: Ident::new(ts_name.into(), DUMMY_SP, SyntaxContext::empty()),
                                type_ann: Some(Box::new(TsTypeAnn {
                                    span: DUMMY_SP,
                                    type_ann: Box::new(type_compiler.compile(param_type)),
                                })),
                            }),
                        }
                    })
                    .collect();

                let return_type = Some(Box::new(TsTypeAnn {
                    span: DUMMY_SP,
                    type_ann: Box::new(type_compiler.compile(&signature.return_type)),
                }));

                let body_block = Some(self.compile_block(body));

                let function = Function {
                    params,
                    decorators: Vec::new(),
                    span: DUMMY_SP,
                    body: body_block,
                    is_generator: false,
                    is_async: false,
                    type_params: None,
                    return_type,
                    ctxt: SyntaxContext::empty(),
                };

                let fn_decl = Decl::Fn(FnDecl {
                    ident,
                    declare: false,
                    function: Box::new(function),
                });

                // Each function in the namespace needs to be exported
                namespace_items.push(ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(ExportDecl {
                    span: DUMMY_SP,
                    decl: fn_decl,
                })));
            }
        }

        if namespace_items.is_empty() {
            return None;
        }

        // Create the namespace declaration
        let namespace_decl = TsModuleDecl {
            span: DUMMY_SP,
            declare: false,
            global: false,
            namespace: true, // This makes it a namespace (not a module)
            id: TsModuleName::Ident(Ident::new(
                type_name.into(),
                DUMMY_SP,
                SyntaxContext::empty(),
            )),
            body: Some(TsNamespaceBody::TsModuleBlock(TsModuleBlock {
                span: DUMMY_SP,
                body: namespace_items,
            })),
        };

        Some(vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
            ExportDecl {
                span: DUMMY_SP,
                decl: Decl::TsModule(Box::new(namespace_decl)),
            },
        ))])
    }
}
