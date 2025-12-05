use crate::registry::{SemanticAnalyzer, SymbolInfo};
use crate::semantic::ResolvedItem;
use syn;

impl<'a> SemanticAnalyzer<'a> {
    pub(crate) fn analyze_item_mod(&mut self, item: &syn::ItemMod) -> ResolvedItem {
        let name = item.ident.to_string();

        // Register module symbol with proper SymbolInfo::Module
        let info = SymbolInfo::Module {
            name: name.clone(),
            items: Vec::new(),
        };
        let id = self.module_mut().symbol_table.add(info);
        let _ = self.define_in_scope(name.clone(), id);

        let mut resolved_items = Vec::new();
        if let Some((_, content)) = &item.content {
            // Enter module scope
            self.enter_scope(crate::semantic::ScopeKind::Module);

            // First pass: pre-declare all types and functions in the module
            for it in content {
                match it {
                    syn::Item::Struct(s) => {
                        self.pre_declare_struct(s);
                    }
                    syn::Item::Enum(e) => {
                        self.pre_declare_enum(e);
                    }
                    syn::Item::Trait(t) => {
                        self.pre_declare_trait(t);
                    }
                    syn::Item::Fn(f) => {
                        self.pre_declare_fn(f);
                    }
                    _ => {}
                }
            }

            // Second pass: analyze all items in detail
            for it in content {
                resolved_items.push(self.analyze_item(it));
            }

            // Restore outer scope
            self.leave_scope();
        }

        ResolvedItem::Module {
            id,
            items: resolved_items,
        }
    }
}
