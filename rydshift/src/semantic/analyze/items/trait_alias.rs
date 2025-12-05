use crate::registry::{SemanticAnalyzer, SymbolInfo};
use crate::semantic::ResolvedItem;

impl<'a> SemanticAnalyzer<'a> {
    /// Pre-declares a trait alias so it can be used in bounds before its full definition.
    pub(crate) fn pre_declare_trait_alias(&mut self, item: &syn::ItemTraitAlias) {
        let name = item.ident.to_string();

        // Pre-declare with empty bounds - will be populated in analyze_item_trait_alias
        let info = SymbolInfo::TraitAlias {
            name: name.clone(),
            bounds: Vec::new(),
            generics: Vec::new(),
        };

        let id = self.module_mut().symbol_table.add(info);
        let _ = self.define_in_scope(name, id);
    }

    /// Analyzes a trait alias declaration.
    ///
    /// Rust: `trait Foo = Bar + Baz;`
    /// This creates a new trait name that is equivalent to implementing multiple traits.
    pub(crate) fn analyze_item_trait_alias(
        &mut self,
        item: &syn::ItemTraitAlias,
    ) -> ResolvedItem {
        let name = item.ident.to_string();

        // Resolve ID from pre-pass, or create if nested
        let id = if let Some(id) = self.resolve_in_scope(&name) {
            id
        } else {
            // Nested trait alias case (defined inside a function/block)
            let info = SymbolInfo::TraitAlias {
                name: name.clone(),
                bounds: Vec::new(),
                generics: Vec::new(),
            };
            let id = self.module_mut().symbol_table.add(info);
            let _ = self.define_in_scope(name.clone(), id);
            id
        };

        // Enter generic scope for type parameter resolution
        self.enter_generic_scope(&item.generics);
        let generics = self.collect_generic_params(&item.generics);

        // Resolve trait bounds: trait Foo = Bar + Baz + Send;
        let mut bounds = Vec::new();
        for bound in &item.bounds {
            if let syn::TypeParamBound::Trait(trait_bound) = bound {
                // Convert the trait path to a type for resolution
                let ty = syn::Type::Path(syn::TypePath {
                    qself: None,
                    path: trait_bound.path.clone(),
                });
                bounds.push(self.resolve_type(&ty));
            }
            // Note: Lifetime bounds are ignored for TypeScript/JavaScript generation
        }

        // Update symbol info with resolved bounds and generics
        if let Some(SymbolInfo::TraitAlias {
            bounds: stored_bounds,
            generics: stored_generics,
            ..
        }) = self.module_mut().symbol_table.get_mut(id)
        {
            *stored_bounds = bounds;
            *stored_generics = generics;
        }

        self.leave_generic_scope();

        ResolvedItem::TraitAlias { id }
    }
}
