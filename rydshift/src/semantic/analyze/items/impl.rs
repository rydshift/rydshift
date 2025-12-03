use crate::semantic::{
    FunctionType, GenericParamDef, ResolvedItem, ResolvedType, SemanticAnalyzer, SymbolId,
    SymbolInfo,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn analyze_item_impl(&mut self, item: &syn::ItemImpl) -> ResolvedItem<'id> {
        // 1. Resolve Self Type
        let self_ty = self.resolve_type(&item.self_ty);

        // Extract the type name for Self resolution and qualified method names
        let type_name = match &self_ty {
            crate::semantic::ResolvedType::Named(named) => Some(named.name.clone()),
            _ => None,
        };

        // We need the SymbolId of the self type to attach methods.
        // This assumes self_ty resolves to a NamedType.
        let type_id = match &self_ty {
            crate::semantic::ResolvedType::Named(named) => named.id,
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

        // 3. Set current_self_type_name for Self:: resolution
        let previous_self_type = self.current_self_type_name.take();
        self.current_self_type_name = type_name.clone();

        // 4. Analyze Items (Methods)
        let mut resolved_items = Vec::new();

        for impl_item in &item.items {
            if let syn::ImplItem::Fn(method) = impl_item {
                let resolved_method = self.analyze_impl_method(method, &self_ty, type_name.as_deref());
                resolved_items.push(resolved_method);
            }
        }

        // Restore previous self type
        self.current_self_type_name = previous_self_type;

        ResolvedItem::Impl {
            trait_id,
            type_id,
            items: resolved_items,
        }
    }

    /// Analyze a method within an impl block
    fn analyze_impl_method(
        &mut self,
        method: &syn::ImplItemFn,
        self_ty: &ResolvedType<'id>,
        type_name: Option<&str>,
    ) -> ResolvedItem<'id> {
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
        };

        let id = self.module.symbol_table.add(info);

        // Register with just the method name
        let _ = self.current_scope.define(name.clone(), id);

        // Also register with qualified name (Type::method) for static method resolution
        if let Some(ty_name) = type_name {
            let qualified_name = format!("{}::{}", ty_name, name);
            let _ = self.current_scope.define(qualified_name, id);
        }

        // Analyze Body
        self.function_return_type_stack.push(return_type);

        // Create scope for method body
        let mut fn_scope = self.current_scope.new_child();
        std::mem::swap(&mut self.current_scope, &mut fn_scope);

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
                    let param_id = self.module.symbol_table.add(info);
                    let _ = self.current_scope.define("self".to_string(), param_id);
                }
            }
        }

        let body = self.analyze_block(&method.block);

        std::mem::swap(&mut self.current_scope, &mut fn_scope);
        self.function_return_type_stack.pop();
        self.leave_generic_scope();

        ResolvedItem::Function { id, body }
    }
}
