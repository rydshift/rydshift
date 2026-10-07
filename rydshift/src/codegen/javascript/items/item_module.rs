use super::JsCodegen;
use crate::registry::{SymbolId, SymbolInfo};
use crate::semantic::ResolvedItem;
use oxc_allocator::ArenaVec;
use oxc_ast::ast::Statement;

impl<'a> JsCodegen<'a> {
    pub(crate) fn generate_module(
        &self,
        id: SymbolId,
        items: &[ResolvedItem],
    ) -> Option<ArenaVec<'a, Statement<'a>>> {
        if let SymbolInfo::Module { .. } = self.module.symbol_table.get(id)? {
            let mut body_items = ArenaVec::new_in(self);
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
