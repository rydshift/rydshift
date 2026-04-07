use crate::registry::{SemanticAnalyzer, SymbolInfo};
use crate::semantic::ResolvedItem;

impl<'a> SemanticAnalyzer<'a> {
    pub(crate) fn analyze_item_static(&mut self, item: &syn::ItemStatic) -> ResolvedItem {
        let name = item.ident.to_string();

        // Check if static is mutable
        let is_mutable = matches!(item.mutability, syn::StaticMutability::Mut(_));

        // Resolve the type
        let ty = self.resolve_type(&item.ty);

        // Register in symbol table
        let info = SymbolInfo::Static {
            name: name.clone(),
            ty: ty.clone(),
            is_mutable,
        };
        let id = self.module_mut().symbol_table.add(info);

        // Define in current scope so it can be referenced
        let _ = self.define_in_scope(name, id);

        // Note: We don't analyze the initializer expression here because
        // static initializers in Rust must be const expressions, and we
        // handle them at codegen time as literal values.

        ResolvedItem::Static { id }
    }
}
