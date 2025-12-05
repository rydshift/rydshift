use super::JsCodegen;
use crate::semantic::{ResolvedItem, SymbolId, SymbolInfo};
use swc_core::ecma::ast::ModuleItem;

impl<'a, 'id> JsCodegen<'a, 'id> {
    pub(crate) fn generate_module(
        &self,
        id: SymbolId,
        items: &[ResolvedItem<'id>],
    ) -> Option<Vec<ModuleItem>> {
        let symbol = self.module.symbol_table.get(id)?;

        if let SymbolInfo::Module { name: _, .. } = symbol {
            // For JavaScript output, flatten module items to top level
            // (JavaScript doesn't have native module nesting like TypeScript namespaces)
            let mut body_items: Vec<ModuleItem> = Vec::new();

            for item in items {
                if let Some(generated) = self.generate_item(item) {
                    body_items.extend(generated);
                }
            }

            Some(body_items)
        } else {
            None
        }
    }
}
