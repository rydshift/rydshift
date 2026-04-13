use crate::registry::{SemanticAnalyzer, SymbolInfo};
use crate::semantic::ResolvedItem;
use syn;

impl<'a> SemanticAnalyzer<'a> {
    pub(crate) fn analyze_item_const(&mut self, item: &syn::ItemConst) -> ResolvedItem {
        let name = item.ident.to_string();

        // Resolve the type
        let ty = self.resolve_type(&item.ty);

        // Analyze the value expression
        let value = self.analyze_expr(&item.expr);

        // Register in symbol table
        let info = SymbolInfo::Variable {
            name: name.clone(),
            ty,
        };
        let id = self.module_mut().symbol_table.add(info);

        // Define in current scope so it can be referenced
        let _ = self.define_in_scope(name.clone(), id);

        ResolvedItem::Const { id, name, value }
    }
}
