use crate::registry::{SemanticAnalyzer, SymbolInfo};
use crate::semantic::ResolvedItem;
use syn;

impl<'a> SemanticAnalyzer<'a> {
    pub(crate) fn analyze_item_type_alias(&mut self, item: &syn::ItemType) -> ResolvedItem {
        let name = item.ident.to_string();
        let ty = self.resolve_type(&item.ty);

        let info = SymbolInfo::TypeAlias {
            name: name.clone(),
            target: ty,
        };
        let id = self.module_mut().symbol_table.add(info);
        let _ = self.define_in_scope(name, id);

        ResolvedItem::TypeAlias { id }
    }
}
