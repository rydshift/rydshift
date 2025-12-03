use crate::semantic::{NamedType, ResolvedItem, ResolvedType, SemanticAnalyzer, SymbolId, SymbolInfo};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn analyze_item_use(&mut self, item: &syn::ItemUse) -> ResolvedItem<'id> {
        self.register_use_tree(&item.tree);
        ResolvedItem::Use {
            id: SymbolId(usize::MAX),
        }
    }

    fn register_use_tree(&mut self, tree: &syn::UseTree) {
        match tree {
            syn::UseTree::Path(path) => {
                // recurse
                self.register_use_tree(&path.tree);
            }
            syn::UseTree::Name(name) => {
                let ident = name.ident.to_string();
                self.register_import(&ident, &ident);
            }
            syn::UseTree::Rename(rename) => {
                let ident = rename.rename.to_string();
                // We don't easily know the original name's full path here without passing context,
                // but for semantic analysis of bounds, the local name is what matters.
                let original = rename.ident.to_string();
                self.register_import(&ident, &original);
            }
            syn::UseTree::Group(group) => {
                for item in &group.items {
                    self.register_use_tree(item);
                }
            }
            syn::UseTree::Glob(_) => {
                // Glob imports are hard without full crate resolution.
                // We skip them for now.
            }
        }
    }

    fn register_import(&mut self, name: &str, original_name: &str) {
        // We register imports as TypeAliases to a "Placeholder" named type.
        // This effectively tells the analyzer "This name exists and refers to a type/trait named X".
        // This is enough for `resolve_type` to return a NamedType, which `has_trait_bound` can then match against.
        
        let target = ResolvedType::Named(NamedType {
            name: original_name.to_string(),
            id: SymbolId::stdlib_placeholder(),
            token: self.module.id,
        });

        let info = SymbolInfo::TypeAlias {
            name: name.to_string(),
            target,
        };

        let id = self.module.symbol_table.add(info);
        let _ = self.current_scope.define(name.to_string(), id);
    }
}
