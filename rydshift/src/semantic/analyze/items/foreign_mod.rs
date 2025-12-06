//! Foreign module analysis - handles `extern` blocks and `#[wasm_bindgen]` modules.

use crate::registry::{FunctionType, ResolvedType, SemanticAnalyzer, SymbolId, SymbolInfo};
use crate::semantic::{diagnostic::Diagnostic, ResolvedItem};
use std::collections::HashMap;
use syn;

impl<'a> SemanticAnalyzer<'a> {
    /// Analyze a foreign module (`extern "ABI" { ... }` block).
    ///
    /// This handles two cases:
    /// 1. `#[wasm_bindgen]` attributed blocks - generates imports from WASM glue
    /// 2. Regular `extern` blocks - generates FFI stub functions
    pub(crate) fn analyze_item_foreign_mod(
        &mut self,
        item: &syn::ItemForeignMod,
    ) -> ResolvedItem {
        // Check for #[wasm_bindgen] attribute
        let is_wasm_bindgen = item.attrs.iter().any(|attr| {
            attr.path().is_ident("wasm_bindgen")
        });

        // Extract ABI string (e.g., "C", "system", etc.)
        let abi = item.abi.name.as_ref().map(|lit_str| lit_str.value());

        // Analyze each foreign item and collect functions
        let mut functions: HashMap<String, SymbolId> = HashMap::new();

        for foreign_item in &item.items {
            match foreign_item {
                syn::ForeignItem::Fn(fn_item) => {
                    let fn_id = self.analyze_foreign_fn(fn_item);
                    functions.insert(fn_item.sig.ident.to_string(), fn_id);
                }
                syn::ForeignItem::Static(static_item) => {
                    // Foreign statics are not yet supported
                    self.diagnostics.emit(Diagnostic::warning(format!(
                        "Foreign static `{}` is not yet supported and will be skipped",
                        static_item.ident
                    )));
                    self.diagnostics.emit(Diagnostic::note(
                        "foreign statics require runtime linking which is not available in JavaScript"
                    ));
                }
                syn::ForeignItem::Type(type_item) => {
                    // Foreign types are not yet supported
                    self.diagnostics.emit(Diagnostic::warning(format!(
                        "Foreign type `{}` is not yet supported and will be skipped",
                        type_item.ident
                    )));
                    self.diagnostics.emit(Diagnostic::note(
                        "foreign types are opaque and cannot be represented in JavaScript"
                    ));
                }
                _ => {
                    // Other foreign items (macros, verbatim) are skipped
                }
            }
        }

        // Create and register the appropriate symbol
        if is_wasm_bindgen {
            let import_path = self.extract_wasm_import_path(&item.attrs);
            let info = SymbolInfo::WasmBindgenModule {
                import_path,
                functions,
            };
            let id = self.module_mut().symbol_table.add(info);
            ResolvedItem::WasmBindgenModule { id }
        } else {
            let info = SymbolInfo::ForeignModule { abi, functions };
            let id = self.module_mut().symbol_table.add(info);
            ResolvedItem::ForeignModule { id }
        }
    }

    /// Analyze a foreign function declaration.
    ///
    /// This creates a `SymbolInfo::Function` entry for the foreign function,
    /// allowing it to be called from Rust code with proper type checking.
    fn analyze_foreign_fn(&mut self, fn_item: &syn::ForeignItemFn) -> SymbolId {
        let name = fn_item.sig.ident.to_string();

        // Enter generic scope if function has generics
        self.enter_generic_scope(&fn_item.sig.generics);
        let generics = self.collect_generic_params(&fn_item.sig.generics);

        // Analyze parameters
        let mut param_names = Vec::new();
        let mut param_types = Vec::new();

        for input in &fn_item.sig.inputs {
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
                    // Foreign functions shouldn't have self, but handle it anyway
                    param_names.push("self".to_string());
                    param_types.push(ResolvedType::Unknown);
                }
            }
        }

        // Analyze return type
        let return_type = match &fn_item.sig.output {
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
            param_patterns: Vec::new(), // Foreign functions don't have pattern destructuring
            is_async: fn_item.sig.asyncness.is_some(),
        };

        let id = self.module_mut().symbol_table.add(info);
        // Register in scope so calls can resolve
        let _ = self.define_in_scope(name, id);
        id
    }

    /// Extract the import path from wasm_bindgen attributes.
    ///
    /// Looks for `#[wasm_bindgen(module = "path")]` syntax.
    /// Defaults to `"./pkg/module.js"` if not specified.
    fn extract_wasm_import_path(&self, attrs: &[syn::Attribute]) -> String {
        for attr in attrs {
            if attr.path().is_ident("wasm_bindgen") {
                // Try to parse the attribute arguments
                if let syn::Meta::List(meta_list) = &attr.meta {
                    // Parse the tokens inside the attribute
                    if let Ok(nested) =
                        meta_list.parse_args_with(
                            syn::punctuated::Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated,
                        )
                    {
                        for meta in nested {
                            if let syn::Meta::NameValue(nv) = meta
                                && nv.path.is_ident("module")
                                && let syn::Expr::Lit(expr_lit) = &nv.value
                                && let syn::Lit::Str(lit_str) = &expr_lit.lit
                            {
                                return lit_str.value();
                            }
                        }
                    }
                }
            }
        }

        // Default path if not specified
        "./pkg/module.js".to_string()
    }

}
