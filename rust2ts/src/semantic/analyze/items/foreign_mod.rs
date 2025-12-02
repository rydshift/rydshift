use crate::semantic::{ResolvedItem, SemanticAnalyzer};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn analyze_item_foreign_mod(&mut self, _item: &syn::ItemForeignMod) -> ResolvedItem<'id> {
        ResolvedItem::ForeignModule
    }
}
