use crate::registry::{SemanticAnalyzer, SymbolInfo};
use crate::semantic::ResolvedItem;
use std::collections::HashMap;

impl<'a> SemanticAnalyzer<'a> {
    /// Pre-declares a union so it can be referenced before its full definition.
    pub(crate) fn pre_declare_union(&mut self, item: &syn::ItemUnion) {
        let name = item.ident.to_string();

        // Pre-declare with empty fields - will be populated in analyze_item_union
        let info = SymbolInfo::Union {
            name: name.clone(),
            fields: Vec::new(),
            generics: Vec::new(),
            inherent_methods: HashMap::new(),
            implemented_traits: HashMap::new(),
        };

        let id = self.module_mut().symbol_table.add(info);
        let _ = self.define_in_scope(name, id);
    }

    /// Analyzes a union definition.
    ///
    /// Rust unions are C-style unions where all fields share the same memory location.
    /// Only one field can be meaningfully accessed at a time.
    pub(crate) fn analyze_item_union(&mut self, item: &syn::ItemUnion) -> ResolvedItem {
        let name = item.ident.to_string();

        // Resolve ID from pre-pass, or create if nested
        let id = if let Some(id) = self.resolve_in_scope(&name) {
            id
        } else {
            // Nested union case (defined inside a function/block)
            let info = SymbolInfo::Union {
                name: name.clone(),
                fields: Vec::new(),
                generics: Vec::new(),
                inherent_methods: HashMap::new(),
                implemented_traits: HashMap::new(),
            };
            let id = self.module_mut().symbol_table.add(info);
            let _ = self.define_in_scope(name.clone(), id);
            id
        };

        // Enter generic scope for type parameter resolution
        self.enter_generic_scope(&item.generics);
        let generics = self.collect_generic_params(&item.generics);

        // Resolve fields - unions always have named fields (FieldsNamed)
        let mut resolved_fields = Vec::new();
        for field in &item.fields.named {
            let field_name = field
                .ident
                .as_ref()
                .map(|i| i.to_string())
                .unwrap_or(String::new());
            let field_type = self.resolve_type(&field.ty);
            resolved_fields.push((field_name, field_type));
        }

        // Update symbol info with resolved fields and generics
        if let Some(SymbolInfo::Union {
            fields,
            generics: stored_generics,
            ..
        }) = self.module_mut().symbol_table.get_mut(id)
        {
            *fields = resolved_fields;
            *stored_generics = generics;
        }

        self.leave_generic_scope();

        ResolvedItem::Union { id }
    }
}
