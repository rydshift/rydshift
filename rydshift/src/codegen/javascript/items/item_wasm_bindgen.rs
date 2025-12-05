//! WasmBindgen module code generation - generates imports from WASM glue code.

use super::JsCodegen;
use crate::semantic::{SymbolId, SymbolInfo};
use convert_case::{Case, Casing};
use swc_core::common::{SyntaxContext, DUMMY_SP};
use swc_core::ecma::ast::{
    Ident, ImportDecl, ImportNamedSpecifier, ImportPhase, ImportSpecifier, ModuleDecl, ModuleItem,
    Str,
};

impl<'a, 'id> JsCodegen<'a, 'id> {
    /// Generate JavaScript imports for a wasm-bindgen module.
    ///
    /// Creates import statements from the WASM glue code:
    /// `import { fn1, fn2 } from "./pkg/module.js";`
    pub(crate) fn generate_wasm_bindgen_module(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        let symbol = self.module.symbol_table.get(id)?;

        let SymbolInfo::WasmBindgenModule {
            import_path,
            functions,
        } = symbol
        else {
            return None;
        };

        if functions.is_empty() {
            return None;
        }

        // Generate import specifiers for each function
        let specifiers: Vec<ImportSpecifier> = functions
            .keys()
            .map(|fn_name| {
                let js_name = fn_name.to_case(Case::Camel);
                // If the JS name differs from the original Rust name, use imported alias
                if js_name != *fn_name {
                    ImportSpecifier::Named(ImportNamedSpecifier {
                        span: DUMMY_SP,
                        local: Ident::new(js_name.into(), DUMMY_SP, SyntaxContext::empty()),
                        imported: Some(swc_core::ecma::ast::ModuleExportName::Ident(Ident::new(
                            fn_name.clone().into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ))),
                        is_type_only: false,
                    })
                } else {
                    ImportSpecifier::Named(ImportNamedSpecifier {
                        span: DUMMY_SP,
                        local: Ident::new(js_name.into(), DUMMY_SP, SyntaxContext::empty()),
                        imported: None,
                        is_type_only: false,
                    })
                }
            })
            .collect();

        let import = ModuleItem::ModuleDecl(ModuleDecl::Import(ImportDecl {
            span: DUMMY_SP,
            specifiers,
            src: Box::new(Str {
                span: DUMMY_SP,
                value: import_path.clone().into(),
                raw: None,
            }),
            type_only: false,
            with: None,
            phase: ImportPhase::Evaluation,
        }));

        Some(vec![import])
    }
}
