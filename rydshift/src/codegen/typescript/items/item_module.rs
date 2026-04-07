use super::TsCodegen;
use crate::registry::{SymbolId, SymbolInfo};
use crate::semantic::ResolvedItem;
use convert_case::{Case, Casing};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    Decl, ExportDecl, Ident, ModuleDecl, ModuleItem, TsModuleBlock, TsModuleDecl,
    TsModuleName, TsNamespaceBody,
};

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_module(
        &self,
        id: SymbolId,
        items: &[ResolvedItem],
    ) -> Option<Vec<ModuleItem>> {
        let symbol = self.module.symbol_table.get(id)?;

        if let SymbolInfo::Module { name, .. } = symbol {
            // Convert name to camelCase for TypeScript
            let ts_name = name.to_case(Case::Camel);

            // Generate all items within the module as a namespace
            let mut body_items: Vec<ModuleItem> = Vec::new();

            for item in items {
                if let Some(generated) = self.generate_item(item) {
                    body_items.extend(generated);
                }
            }

            // Create TypeScript namespace: export namespace moduleName { ... }
            let namespace = TsModuleDecl {
                span: DUMMY_SP,
                declare: false,
                global: false,
                namespace: true, // This is a namespace declaration
                id: TsModuleName::Ident(Ident::new(
                    ts_name.into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                )),
                body: Some(TsNamespaceBody::TsModuleBlock(TsModuleBlock {
                    span: DUMMY_SP,
                    body: body_items,
                })),
            };

            Some(vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
                ExportDecl {
                    span: DUMMY_SP,
                    decl: Decl::TsModule(Box::new(namespace)),
                },
            ))])
        } else {
            None
        }
    }
}
