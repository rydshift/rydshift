use crate::semantic::{GenericParamDef, ResolvedItem, SemanticAnalyzer, SymbolInfo};
use std::collections::HashMap;
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn pre_declare_struct(&mut self, item: &syn::ItemStruct) {
        let name = item.ident.to_string();

        // Pre-declare with empty generics - bounds will be populated in analyze_item_struct
        let info = SymbolInfo::Struct {
            name: name.clone(),
            fields: Vec::new(),
            generics: Vec::new(),
            inherent_methods: HashMap::new(),
            implemented_traits: HashMap::new(),
        };

        let id = self.module.symbol_table.add(info);
        // We define it in the scope so it can be resolved by other types
        let _ = self.current_scope.define(name, id);
    }

    pub(crate) fn analyze_item_struct(&mut self, item: &syn::ItemStruct) -> ResolvedItem<'id> {
        let name = item.ident.to_string();

        // 1. Resolve ID (should exist from pre-pass)
        // If it doesn't exist (e.g. defined inside a function?), we might need to define it now.
        // But 'visit_file' only runs pre-pass on top-level items.
        // For nested structs, we need to handle them here.
        let id = if let Some(id) = self.current_scope.resolve(&name, &self.generic_context_stack) {
            id
        } else {
            // Create it now (nested struct case)
            let info = SymbolInfo::Struct {
                name: name.clone(),
                fields: Vec::new(),
                generics: Vec::new(),
                inherent_methods: HashMap::new(),
                implemented_traits: HashMap::new(),
            };
            let id = self.module.symbol_table.add(info);
            let _ = self.current_scope.define(name.clone(), id);
            id
        };

        // 2. Enter Generic Scope - this allows T, U, etc. to be resolved and collects bounds
        self.enter_generic_scope(&item.generics);

        // 3. Collect generic parameters with bounds
        let generics = self.collect_generic_params(&item.generics);

        // 4. Resolve Fields
        let mut resolved_fields = Vec::new();
        for (index, field) in item.fields.iter().enumerate() {
            let field_name = field
                .ident
                .as_ref()
                .map(|i| i.to_string())
                .unwrap_or_else(|| {
                    // Tuple struct fields - use the index as the field name
                    index.to_string()
                });
            let field_type = self.resolve_type(&field.ty);
            resolved_fields.push((field_name, field_type));
        }

        // 5. Update SymbolInfo with fields and generics (with bounds)
        if let Some(SymbolInfo::Struct {
            fields,
            generics: stored_generics,
            ..
        }) = self.module.symbol_table.get_mut(id)
        {
            *fields = resolved_fields;
            *stored_generics = generics;
        }

        self.leave_generic_scope();

        ResolvedItem::Struct { id }
    }
}
