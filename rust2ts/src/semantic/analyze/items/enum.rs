use crate::semantic::{EnumVariant, ResolvedItem, SemanticAnalyzer, SymbolInfo};
use syn;
use std::collections::HashMap;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn pre_declare_enum(&mut self, item: &syn::ItemEnum) {
        let name = item.ident.to_string();
        
        let info = SymbolInfo::Enum {
            name: name.clone(),
            variants: HashMap::new(),
            generics: Vec::new(),
            inherent_methods: HashMap::new(),
            implemented_traits: HashMap::new(),
        };
        
        let id = self.module.symbol_table.add(info);
        let _ = self.current_scope.define(name, id);
    }

    pub(crate) fn analyze_item_enum(&mut self, item: &syn::ItemEnum) -> ResolvedItem<'id> {
        let name = item.ident.to_string();
        
        let id = if let Some(id) = self.current_scope.resolve(&name, &self.generic_context_stack) {
            id
        } else {
             let info = SymbolInfo::Enum {
                name: name.clone(),
                variants: HashMap::new(),
                generics: Vec::new(),
                inherent_methods: HashMap::new(),
                implemented_traits: HashMap::new(),
            };
            let id = self.module.symbol_table.add(info);
            let _ = self.current_scope.define(name.clone(), id);
            id
        };

        let mut resolved_variants = HashMap::new();
        for variant in &item.variants {
            let v_name = variant.ident.to_string();
            let v_data = match &variant.fields {
                syn::Fields::Unit => EnumVariant::Unit,
                syn::Fields::Unnamed(fields) => {
                    let types = fields.unnamed.iter().map(|f| self.resolve_type(&f.ty)).collect();
                    EnumVariant::Tuple(types)
                }
                syn::Fields::Named(fields) => {
                    let named = fields.named.iter().map(|f| {
                        (f.ident.as_ref().unwrap().to_string(), self.resolve_type(&f.ty))
                    }).collect();
                    EnumVariant::Struct(named)
                }
            };
            resolved_variants.insert(v_name, v_data);
        }

        if let Some(SymbolInfo::Enum { variants, .. }) = self.module.symbol_table.get_mut(id) {
            *variants = resolved_variants;
        }

        ResolvedItem::Enum { id }
    }
}
