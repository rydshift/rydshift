use crate::semantic::{EnumVariant, ResolvedItem, SemanticAnalyzer, SymbolInfo};
use syn;
use std::collections::HashMap;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn pre_declare_enum(&mut self, item: &syn::ItemEnum) {
        let name = item.ident.to_string();

        // Extract generic parameter names
        let generics: Vec<String> = item.generics.params.iter()
            .filter_map(|param| {
                if let syn::GenericParam::Type(type_param) = param {
                    Some(type_param.ident.to_string())
                } else {
                    None
                }
            })
            .collect();

        let info = SymbolInfo::Enum {
            name: name.clone(),
            variants: HashMap::new(),
            generics,
            inherent_methods: HashMap::new(),
            implemented_traits: HashMap::new(),
        };

        let id = self.module.symbol_table.add(info);
        let _ = self.current_scope.define(name, id);
    }

    pub(crate) fn analyze_item_enum(&mut self, item: &syn::ItemEnum) -> ResolvedItem<'id> {
        let name = item.ident.to_string();

        // Extract generic parameter names
        let generics: Vec<String> = item.generics.params.iter()
            .filter_map(|param| {
                if let syn::GenericParam::Type(type_param) = param {
                    Some(type_param.ident.to_string())
                } else {
                    None
                }
            })
            .collect();

        let id = if let Some(id) = self.current_scope.resolve(&name, &self.generic_context_stack) {
            id
        } else {
            let info = SymbolInfo::Enum {
                name: name.clone(),
                variants: HashMap::new(),
                generics: generics.clone(),
                inherent_methods: HashMap::new(),
                implemented_traits: HashMap::new(),
            };
            let id = self.module.symbol_table.add(info);
            let _ = self.current_scope.define(name.clone(), id);
            id
        };

        // Enter generic scope - this allows T, U, etc. to be resolved in variants
        self.enter_generic_scope(&item.generics);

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

        self.leave_generic_scope();

        ResolvedItem::Enum { id }
    }
}
