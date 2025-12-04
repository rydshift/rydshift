use crate::semantic::{
    context::ResolvedImport, NamedType, ResolvedItem, ResolvedType, SemanticAnalyzer, SymbolId,
    SymbolInfo,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn analyze_item_use(&mut self, item: &syn::ItemUse) -> ResolvedItem<'id> {
        // Start with an empty path; build it as we recurse
        let mut path = Vec::new();
        self.register_use_tree(&item.tree, &mut path);
        ResolvedItem::Use {
            id: SymbolId(usize::MAX),
        }
    }

    fn register_use_tree(&mut self, tree: &syn::UseTree, current_path: &mut Vec<String>) {
        match tree {
            syn::UseTree::Path(path) => {
                current_path.push(path.ident.to_string());
                self.register_use_tree(&path.tree, current_path);
                current_path.pop();
            }
            syn::UseTree::Name(name) => {
                let ident = name.ident.to_string();
                let mut full_path = current_path.clone();
                full_path.push(ident.clone());
                self.register_import(&ident, &full_path, false);
            }
            syn::UseTree::Rename(rename) => {
                let local_name = rename.rename.to_string();
                let original = rename.ident.to_string();
                let mut full_path = current_path.clone();
                full_path.push(original);
                self.register_import(&local_name, &full_path, false);
            }
            syn::UseTree::Group(group) => {
                for item in &group.items {
                    self.register_use_tree(item, current_path);
                }
            }
            syn::UseTree::Glob(_) => {
                // Register glob import for later resolution
                let full_path = current_path.clone();
                self.register_glob_import(&full_path);
            }
        }
    }

    fn register_import(&mut self, local_name: &str, path: &[String], is_glob: bool) {
        // Get the original name (last segment of path)
        let original_name = path.last().map(|s| s.as_str()).unwrap_or(local_name);

        // Create TypeAlias for scope resolution (existing behavior)
        let target = ResolvedType::Named(NamedType {
            name: original_name.to_string(),
            id: SymbolId::stdlib_placeholder(),
            token: self.module().id,
        });

        let info = SymbolInfo::TypeAlias {
            name: local_name.to_string(),
            target,
        };

        let id = self.module_mut().symbol_table.add(info);
        let _ = self.define_in_scope(local_name.to_string(), id);

        // Add to imports Vec for cross-module resolution
        self.module_mut().imports.push(ResolvedImport {
            local_name: local_name.to_string(),
            path: path.to_vec(),
            symbol_id: Some(id),
            is_glob,
        });
    }

    fn register_glob_import(&mut self, path: &[String]) {
        // For glob imports, we can't create specific TypeAliases
        // Just record the import for later cross-module resolution
        self.module_mut().imports.push(ResolvedImport {
            local_name: "*".to_string(),
            path: path.to_vec(),
            symbol_id: None,
            is_glob: true,
        });
    }
}
