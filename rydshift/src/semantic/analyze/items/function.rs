use crate::registry::{FunctionType, ResolvedType, SemanticAnalyzer, SymbolInfo};
use crate::semantic::ResolvedItem;
use syn;

impl<'a> SemanticAnalyzer<'a> {
    /// Pre-declare a function so it can be referenced before its full analysis.
    /// This enables forward references to functions defined later in the file.
    pub(crate) fn pre_declare_fn(&mut self, item: &syn::ItemFn) {
        let name = item.sig.ident.to_string();

        // Enter generic scope for type resolution (this also collects bounds)
        self.enter_generic_scope(&item.sig.generics);

        // Extract generic parameters with their bounds
        let generics = self.collect_generic_params(&item.sig.generics);

        // Create basic parameter types (resolve types but not bodies)
        let mut param_names = Vec::new();
        let mut param_types = Vec::new();
        for input in &item.sig.inputs {
            match input {
                syn::FnArg::Typed(pat_type) => {
                    let ty = self.resolve_type(&pat_type.ty);
                    param_types.push(ty);
                    // Extract parameter name from pattern
                    let param_name = if let syn::Pat::Ident(pat_ident) = &*pat_type.pat {
                        pat_ident.ident.to_string()
                    } else {
                        format!("arg{}", param_names.len())
                    };
                    param_names.push(param_name);
                }
                syn::FnArg::Receiver(_) => {
                    param_names.push("self".to_string());
                    param_types.push(ResolvedType::Unknown);
                }
            }
        }

        // Analyze Return Type
        let return_type = match &item.sig.output {
            syn::ReturnType::Default => ResolvedType::Unit,
            syn::ReturnType::Type(_, ty) => self.resolve_type(ty),
        };

        self.leave_generic_scope();

        let signature = FunctionType {
            param_names,
            param_types,
            return_type: Box::new(return_type),
        };

        let info = SymbolInfo::Function {
            name: name.clone(),
            signature,
            generics,
            owner_type: None,
            param_patterns: Vec::new(), // Populated in full analysis
            is_async: item.sig.asyncness.is_some(),
        };

        let id = self.module_mut().symbol_table.add(info);
        let _ = self.define_in_scope(name, id);
    }

    pub(crate) fn analyze_item_fn(&mut self, item: &syn::ItemFn) -> ResolvedItem {
        let name = item.sig.ident.to_string();

        // 1. Enter Generic Scope - this allows T, U, etc. to be resolved
        self.enter_generic_scope(&item.sig.generics);

        // 2. Analyze Parameters - first pass just collects names and types
        // We record which parameters have complex patterns but don't analyze them yet
        let mut param_names = Vec::new();
        let mut param_types = Vec::new();
        let mut has_complex_pattern = Vec::new();
        for input in &item.sig.inputs {
            match input {
                syn::FnArg::Typed(pat_type) => {
                    let ty = self.resolve_type(&pat_type.ty);
                    param_types.push(ty);
                    // Extract parameter name from pattern
                    let (param_name, is_complex) =
                        if let syn::Pat::Ident(pat_ident) = &*pat_type.pat {
                            // Simple identifier - no destructuring needed
                            (pat_ident.ident.to_string(), false)
                        } else {
                            // Complex pattern - will be analyzed in function scope
                            (format!("arg{}", param_names.len()), true)
                        };
                    param_names.push(param_name);
                    has_complex_pattern.push(is_complex);
                }
                syn::FnArg::Receiver(_) => {
                    // self argument
                    param_names.push("self".to_string());
                    param_types.push(ResolvedType::Unknown);
                    has_complex_pattern.push(false);
                }
            }
        }

        // 3. Analyze Return Type
        let return_type = match &item.sig.output {
            syn::ReturnType::Default => ResolvedType::Unit,
            syn::ReturnType::Type(_, ty) => self.resolve_type(ty),
        };

        let signature = FunctionType {
            param_names: param_names.clone(),
            param_types: param_types.clone(),
            return_type: Box::new(return_type.clone()),
        };

        // 4. Register Symbol - check if already pre-declared
        // We'll update param_patterns after analyzing them in the function scope
        let id = if let Some(existing_id) = self.resolve_in_scope(&name) {
            existing_id
        } else {
            // Create new symbol (nested function case)
            let generics = self.collect_generic_params(&item.sig.generics);
            let info = SymbolInfo::Function {
                name: name.clone(),
                signature,
                generics,
                owner_type: None, // Standalone function, not in an impl block
                param_patterns: Vec::new(), // Will be populated after analyzing in function scope
                is_async: item.sig.asyncness.is_some(),
            };
            let id = self.module_mut().symbol_table.add(info);
            let _ = self.define_in_scope(name.clone(), id);
            id
        };

        // 5. Analyze Body
        self.enter_function(
            return_type,
            item.sig.asyncness.is_some(),
            item.sig.unsafety.is_some(),
        );
        self.enter_scope(crate::semantic::ScopeKind::Function);

        // Bind arguments to scope - analyze each parameter pattern WITH type info
        // Also capture patterns for destructuring codegen
        let mut param_patterns = Vec::new();
        let mut type_idx = 0;
        for input in item.sig.inputs.iter() {
            match input {
                syn::FnArg::Typed(pat_type) => {
                    // Get the resolved type for this parameter
                    let param_type = param_types
                        .get(type_idx)
                        .cloned()
                        .unwrap_or(ResolvedType::Unknown);
                    // Analyze the pattern WITH type - this registers the variable with correct type
                    let pattern = self.analyze_pattern_with_type(&pat_type.pat, &param_type);
                    // Only store complex patterns (not simple identifiers)
                    if has_complex_pattern.get(type_idx).copied().unwrap_or(false) {
                        param_patterns.push(Some(pattern));
                    } else {
                        param_patterns.push(None);
                    }
                    type_idx += 1;
                }
                syn::FnArg::Receiver(_) => {
                    // self parameter - register as "self" variable
                    let info = SymbolInfo::Variable {
                        name: "self".to_string(),
                        ty: ResolvedType::Unknown,
                    };
                    let param_id = self.module_mut().symbol_table.add(info);
                    let _ = self.define_in_scope("self".to_string(), param_id);
                    param_patterns.push(None);
                    type_idx += 1;
                }
            }
        }

        // Update the symbol with the param_patterns analyzed in function scope
        if let Some(SymbolInfo::Function {
            param_patterns: existing_patterns,
            ..
        }) = self.module_mut().symbol_table.get_mut(id)
        {
            *existing_patterns = param_patterns;
        }

        let body = self.analyze_block(&item.block);

        self.leave_scope();
        self.leave_function();

        self.leave_generic_scope();

        ResolvedItem::Function { id, body }
    }
}
