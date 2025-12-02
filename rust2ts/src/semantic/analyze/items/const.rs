use crate::semantic::{ResolvedItem, SemanticAnalyzer, SymbolId};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn analyze_item_const(&mut self, _item: &syn::ItemConst) -> ResolvedItem<'id> {
        // Placeholder
        ResolvedItem::Const { id: SymbolId(usize::MAX) }
    }
}
