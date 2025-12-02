use crate::semantic::{ResolvedItem, SemanticAnalyzer, SymbolInfo};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn analyze_item_mod(&mut self, item: &syn::ItemMod) -> ResolvedItem<'id> {
        let name = item.ident.to_string();
        
        // Register module symbol?
        // Ideally yes.
        let info = SymbolInfo::WasmBindgenModule { functions: std::collections::HashMap::new() }; // Placeholder
        let id = self.module.symbol_table.add(info);
        let _ = self.current_scope.define(name.clone(), id);

        let mut items = Vec::new();
        if let Some((_, content)) = &item.content {
            // Enter module scope
            let mut mod_scope = self.current_scope.new_child();
            std::mem::swap(&mut self.current_scope, &mut mod_scope);

            for it in content {
                items.push(self.analyze_item(it));
            }

            std::mem::swap(&mut self.current_scope, &mut mod_scope);
        }

        ResolvedItem::Module { id, items }
    }
}
