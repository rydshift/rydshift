use crate::registry::{FunctionType, ResolvedType, SemanticAnalyzer, SymbolId, SymbolInfo};
use crate::semantic::ResolvedItem;
use syn;

impl<'a> SemanticAnalyzer<'a> {
    pub(crate) fn analyze_item_impl(&mut self, item: &syn::ItemImpl) -> ResolvedItem {
        // 1. Resolve Self Type
        let self_ty = self.resolve_type(&item.self_ty);

        // Extract the type name for Self resolution and qualified method names
        let type_name = match &self_ty {
            crate::registry::ResolvedType::Named(named) => Some(named.name.clone()),
            _ => None,
        };

        // We need the SymbolId of the self type to attach methods.
        // This assumes self_ty resolves to a NamedType.
        let type_id = match &self_ty {
            crate::registry::ResolvedType::Named(named) => named.id,
            _ => SymbolId(usize::MAX), // Error handling needed
        };

        // 2. Resolve Trait (if any)
        let trait_id = if let Some((_, _path, _)) = &item.trait_ {
            // Resolve trait path to ID
            // Placeholder
            None
        } else {
            None
        };

        // 3. Push a function frame with the self type for Self:: resolution
        let has_self_type = type_name.is_some();
        if let Some(ref ty_name) = type_name {
            self.enter_method(ResolvedType::Unit, false, false, ty_name.clone());
        }

        // 4. Enter impl block scope
        self.enter_scope(crate::semantic::ScopeKind::Impl);

        // Register "Self" as a symbol alias in the impl scope
        if type_id.0 != usize::MAX {
            let _ = self.define_in_scope("Self".to_string(), type_id);
        }

        // 5. Analyze Items (Methods) and collect method IDs
        let mut resolved_items = Vec::new();
        let mut method_ids: Vec<(String, SymbolId)> = Vec::new();

        for impl_item in &item.items {
            if let syn::ImplItem::Fn(method) = impl_item {
                let method_name = method.sig.ident.to_string();
                let resolved_method =
                    self.analyze_impl_method(method, &self_ty, type_name.as_deref());

                // Extract the method's SymbolId from the resolved item
                if let ResolvedItem::Function { id, .. } = &resolved_method {
                    method_ids.push((method_name, *id));
                }

                resolved_items.push(resolved_method);
            }
        }

        // Leave impl block scope
        self.leave_scope();

        // Restore previous self type
        if has_self_type {
            self.fn_stack.pop();
        }

        // 6. Register methods on the target type's inherent_methods
        // This allows Type::method resolution to work
        if trait_id.is_none() {
            // Inherent impl (not a trait impl)
            self.register_inherent_methods(type_id, &method_ids);
        }

        ResolvedItem::Impl {
            trait_id,
            type_id,
            items: resolved_items,
        }
    }

    /// Register methods as inherent methods on the target type
    fn register_inherent_methods(&mut self, type_id: SymbolId, methods: &[(String, SymbolId)]) {
        if let Some(info) = self.module_mut().symbol_table.get_mut(type_id) {
            match info {
                SymbolInfo::Struct {
                    inherent_methods, ..
                } => {
                    for (name, id) in methods {
                        inherent_methods.insert(name.clone(), *id);
                    }
                }
                SymbolInfo::Enum {
                    inherent_methods, ..
                } => {
                    for (name, id) in methods {
                        inherent_methods.insert(name.clone(), *id);
                    }
                }
                SymbolInfo::Union {
                    inherent_methods, ..
                } => {
                    for (name, id) in methods {
                        inherent_methods.insert(name.clone(), *id);
                    }
                }
                _ => {}
            }
        }
    }

    /// Analyze a method within an impl block
    fn analyze_impl_method(
        &mut self,
        method: &syn::ImplItemFn,
        self_ty: &ResolvedType,
        type_name: Option<&str>,
    ) -> ResolvedItem {
        let name = method.sig.ident.to_string();

        // Enter generic scope for method generics (collects bounds)
        self.enter_generic_scope(&method.sig.generics);

        // Collect generic parameters with bounds
        let generics = self.collect_generic_params(&method.sig.generics);

        // Analyze Parameters
        let mut param_names = Vec::new();
        let mut param_types = Vec::new();
        let mut param_patterns = Vec::new();

        for input in &method.sig.inputs {
            match input {
                syn::FnArg::Typed(pat_type) => {
                    let ty = self.resolve_type(&pat_type.ty);
                    param_types.push(ty);
                    // Extract parameter name from pattern
                    let (param_name, pattern) = if let syn::Pat::Ident(pat_ident) = &*pat_type.pat {
                        // Simple identifier - no destructuring needed
                        (pat_ident.ident.to_string(), None)
                    } else {
                        // Complex pattern - needs destructuring
                        let pattern = self.analyze_pattern(&pat_type.pat);
                        (format!("arg{}", param_names.len()), Some(pattern))
                    };
                    param_names.push(param_name);
                    param_patterns.push(pattern);
                }
                syn::FnArg::Receiver(_) => {
                    // self parameter - use the self type
                    param_names.push("self".to_string());
                    param_types.push(self_ty.clone());
                    param_patterns.push(None);
                }
            }
        }

        // Analyze Return Type
        let return_type = match &method.sig.output {
            syn::ReturnType::Default => ResolvedType::Unit,
            syn::ReturnType::Type(_, ty) => self.resolve_type(ty),
        };

        let signature = FunctionType {
            param_names: param_names.clone(),
            param_types: param_types.clone(),
            return_type: Box::new(return_type.clone()),
        };

        // Register Symbol with the method name (for codegen to use)
        let info = SymbolInfo::Function {
            name: name.clone(),
            signature: signature.clone(),
            generics,
            owner_type: type_name.map(|s| s.to_string()),
            param_patterns,
            is_async: method.sig.asyncness.is_some(),
        };

        let id = self.module_mut().symbol_table.add(info);

        // Register with just the method name
        let _ = self.define_in_scope(name.clone(), id);

        // Also register with qualified name (Type::method) for static method resolution
        if let Some(ty_name) = type_name {
            let qualified_name = format!("{}::{}", ty_name, name);
            let _ = self.define_in_scope(qualified_name, id);
        }

        // Analyze Body - use enter_method to preserve self type for Self resolution
        if let Some(ty_name) = type_name {
            self.enter_method(
                return_type,
                method.sig.asyncness.is_some(),
                method.sig.unsafety.is_some(),
                ty_name.to_string(),
            );
        } else {
            self.enter_function(
                return_type,
                method.sig.asyncness.is_some(),
                method.sig.unsafety.is_some(),
            );
        }
        self.enter_scope(crate::semantic::ScopeKind::Function);

        // Bind arguments to scope
        for input in &method.sig.inputs {
            match input {
                syn::FnArg::Typed(pat_type) => {
                    let _ = self.analyze_pattern(&pat_type.pat);
                }
                syn::FnArg::Receiver(_) => {
                    // Register "self" in scope
                    let info = SymbolInfo::Variable {
                        name: "self".to_string(),
                        ty: self_ty.clone(),
                    };
                    let param_id = self.module_mut().symbol_table.add(info);
                    let _ = self.define_in_scope("self".to_string(), param_id);
                }
            }
        }

        let body = self.analyze_block(&method.block);

        self.leave_scope();
        self.leave_function();
        self.leave_generic_scope();

        ResolvedItem::Function { id, body }
    }
}
