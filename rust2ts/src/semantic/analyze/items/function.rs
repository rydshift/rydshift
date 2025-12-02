use crate::semantic::{FunctionType, ResolvedItem, ResolvedType, SemanticAnalyzer, SymbolInfo};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Pre-declare a function so it can be referenced before its full analysis.
    /// This enables forward references to functions defined later in the file.
    pub(crate) fn pre_declare_fn(&mut self, item: &syn::ItemFn) {
        let name = item.sig.ident.to_string();

        // Extract generic parameter names
        let generics: Vec<String> = item
            .sig
            .generics
            .params
            .iter()
            .filter_map(|param| {
                if let syn::GenericParam::Type(type_param) = param {
                    Some(type_param.ident.to_string())
                } else {
                    None
                }
            })
            .collect();

        // Enter generic scope for type resolution
        self.enter_generic_scope(&item.sig.generics);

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
        };

        let id = self.module.symbol_table.add(info);
        let _ = self.current_scope.define(name, id);
    }

    pub(crate) fn analyze_item_fn(&mut self, item: &syn::ItemFn) -> ResolvedItem<'id> {
        let name = item.sig.ident.to_string();

        // 1. Enter Generic Scope - this allows T, U, etc. to be resolved
        self.enter_generic_scope(&item.sig.generics);

        // 2. Analyze Parameters
        let mut param_names = Vec::new();
        let mut param_types = Vec::new();
        let mut param_patterns = Vec::new();
        for input in &item.sig.inputs {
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
                    // self argument
                    param_names.push("self".to_string());
                    param_types.push(ResolvedType::Unknown);
                    param_patterns.push(None);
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
        let id = if let Some(existing_id) = self
            .current_scope
            .resolve(&name, &self.generic_context_stack)
        {
            // Update the pre-declared symbol with param_patterns
            if let Some(SymbolInfo::Function {
                param_patterns: existing_patterns,
                ..
            }) = self.module.symbol_table.get_mut(existing_id)
            {
                *existing_patterns = param_patterns;
            }
            existing_id
        } else {
            // Create new symbol (nested function case)
            let info = SymbolInfo::Function {
                name: name.clone(),
                signature,
                generics: Vec::new(),
                owner_type: None, // Standalone function, not in an impl block
                param_patterns,
            };
            let id = self.module.symbol_table.add(info);
            let _ = self.current_scope.define(name.clone(), id);
            id
        };

        // 5. Analyze Body
        self.function_return_type_stack.push(return_type);

        // Scope for function body
        let mut fn_scope = self.current_scope.new_child();
        std::mem::swap(&mut self.current_scope, &mut fn_scope);

        // Bind arguments to scope - analyze each parameter pattern
        for input in item.sig.inputs.iter() {
            match input {
                syn::FnArg::Typed(pat_type) => {
                    // Analyze the pattern - this registers the variable in the scope
                    let _ = self.analyze_pattern(&pat_type.pat);
                }
                syn::FnArg::Receiver(_) => {
                    // self parameter - register as "self" variable
                    let info = SymbolInfo::Variable {
                        name: "self".to_string(),
                        ty: ResolvedType::Unknown,
                    };
                    let param_id = self.module.symbol_table.add(info);
                    let _ = self.current_scope.define("self".to_string(), param_id);
                }
            }
        }

        let body = self.analyze_block(&item.block);

        std::mem::swap(&mut self.current_scope, &mut fn_scope);
        self.function_return_type_stack.pop();

        self.leave_generic_scope();

        ResolvedItem::Function { id, body }
    }
}
