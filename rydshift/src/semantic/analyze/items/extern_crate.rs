use crate::registry::{SemanticAnalyzer, SymbolInfo};
use crate::semantic::ResolvedItem;

impl<'a> SemanticAnalyzer<'a> {
    /// Analyzes an `extern crate` declaration.
    ///
    /// Note: `extern crate` is mostly obsolete with Rust 2018 edition since
    /// dependencies are automatically available. However, it's still used for
    /// cases like `extern crate alloc;` or when renaming crates.
    pub(crate) fn analyze_item_extern_crate(
        &mut self,
        item: &syn::ItemExternCrate,
    ) -> ResolvedItem {
        let name = item.ident.to_string();
        let alias = item.rename.as_ref().map(|(_, ident)| ident.to_string());

        // The local name is the alias if provided, otherwise the crate name
        let local_name = alias.clone().unwrap_or_else(|| name.clone());

        let info = SymbolInfo::ExternCrate {
            name: name.clone(),
            alias: alias.clone(),
        };

        let id = self.module_mut().symbol_table.add(info);
        let _ = self.define_in_scope(local_name, id);

        ResolvedItem::ExternCrate { id }
    }
}
