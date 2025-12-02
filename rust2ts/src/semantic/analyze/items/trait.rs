use crate::semantic::{FunctionType, GenericParamDef, ResolvedItem, ResolvedType, SemanticAnalyzer, SymbolInfo};
use std::collections::HashMap;
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn pre_declare_trait(&mut self, item: &syn::ItemTrait) {
        let name = item.ident.to_string();

        // Enter generic scope so we can resolve types within the trait
        self.enter_generic_scope(&item.generics);

        // Parse generics (must be after enter_generic_scope)
        let generics = self.collect_generic_params(&item.generics);

        // Parse associated types
        let mut associated_types = Vec::new();
        for trait_item in &item.items {
            if let syn::TraitItem::Type(type_item) = trait_item {
                associated_types.push(type_item.ident.to_string());
            }
        }

        // Parse method signatures
        let mut method_signatures = HashMap::new();
        for trait_item in &item.items {
            if let syn::TraitItem::Fn(fn_item) = trait_item {
                let method_name = fn_item.sig.ident.to_string();

                // Parse parameter names and types
                let mut param_names = Vec::new();
                let mut param_types = Vec::new();

                for input in &fn_item.sig.inputs {
                    match input {
                        syn::FnArg::Receiver(receiver) => {
                            // self, &self, &mut self -> skip for interface
                            // But we might want to include it differently
                            param_names.push("self".to_string());
                            // For TypeScript interface, self becomes the object itself
                            // We'll mark this as a special "Self" type
                            if receiver.reference.is_some() {
                                param_types.push(ResolvedType::Named(crate::semantic::NamedType {
                                    name: "Self".to_string(),
                                    id: crate::semantic::SymbolId(usize::MAX),
                                    token: self.module.id,
                                }));
                            } else {
                                param_types.push(ResolvedType::Named(crate::semantic::NamedType {
                                    name: "Self".to_string(),
                                    id: crate::semantic::SymbolId(usize::MAX),
                                    token: self.module.id,
                                }));
                            }
                        }
                        syn::FnArg::Typed(pat_type) => {
                            // Extract parameter name
                            let param_name = match pat_type.pat.as_ref() {
                                syn::Pat::Ident(pat_ident) => pat_ident.ident.to_string(),
                                _ => "_".to_string(),
                            };
                            param_names.push(param_name);
                            param_types.push(self.resolve_type(&pat_type.ty));
                        }
                    }
                }

                // Parse return type
                let return_type = match &fn_item.sig.output {
                    syn::ReturnType::Default => ResolvedType::Unit,
                    syn::ReturnType::Type(_, ty) => self.resolve_type(ty),
                };

                let signature = FunctionType {
                    param_names,
                    param_types,
                    return_type: Box::new(return_type),
                };

                method_signatures.insert(method_name, signature);
            }
        }

        let info = SymbolInfo::Trait {
            name: name.clone(),
            generics,
            associated_types,
            method_signatures,
        };
        let id = self.module.symbol_table.add(info);
        let _ = self.current_scope.define(name, id);

        // Leave generic scope
        self.leave_generic_scope();
    }

    pub(crate) fn analyze_item_trait(&mut self, item: &syn::ItemTrait) -> ResolvedItem<'id> {
        let name = item.ident.to_string();
        let id = self.current_scope.resolve(&name, &self.generic_context_stack).unwrap();

        ResolvedItem::Trait { id }
    }
}
