use crate::semantic::{ResolvedItem, SemanticAnalyzer, SymbolId};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn analyze_item_use(&mut self, _item: &syn::ItemUse) -> ResolvedItem<'id> {
         // Placeholder
        ResolvedItem::Use { id: SymbolId(usize::MAX) }
    }
}
