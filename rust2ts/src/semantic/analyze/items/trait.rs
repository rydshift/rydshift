use crate::semantic::{ResolvedItem, SemanticAnalyzer, SymbolInfo};
use syn;
use std::collections::HashMap;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn pre_declare_trait(&mut self, item: &syn::ItemTrait) {
        let name = item.ident.to_string();
        let info = SymbolInfo::Trait {
            name: name.clone(),
            methods: HashMap::new(),
        };
        let id = self.module.symbol_table.add(info);
        let _ = self.current_scope.define(name, id);
    }

    pub(crate) fn analyze_item_trait(&mut self, item: &syn::ItemTrait) -> ResolvedItem<'id> {
        let name = item.ident.to_string();
        let id = self.current_scope.resolve(&name, &self.generic_context_stack).unwrap();

        ResolvedItem::Trait { id }
    }
}
