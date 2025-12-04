use crate::semantic::{ResolvedItem, SemanticAnalyzer, SymbolInfo};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn analyze_item_type_alias(&mut self, item: &syn::ItemType) -> ResolvedItem<'id> {
        let name = item.ident.to_string();
        let ty = self.resolve_type(&item.ty);
        
        let info = SymbolInfo::TypeAlias { name: name.clone(), target: ty };
        let id = self.module_mut().symbol_table.add(info);
        let _ = self.define_in_scope(name, id);

        ResolvedItem::TypeAlias { id }
    }
}
