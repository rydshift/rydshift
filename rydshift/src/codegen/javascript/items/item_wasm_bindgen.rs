//! WasmBindgen module code generation.

use super::JsCodegen;
use crate::registry::{SymbolId, SymbolInfo};
use convert_case::{Case, Casing};
use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
    BindingIdentifier, ImportDeclarationSpecifier, ImportOrExportKind, ModuleExportName, Statement,
    StringLiteral,
};
use oxc_ast::ast::{Ident, Str};
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    pub(crate) fn generate_wasm_bindgen_module(
        &self,
        id: SymbolId,
    ) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::WasmBindgenModule {
            import_path,
            functions,
        } = self.module.symbol_table.get(id)?
        else {
            return None;
        };
        if functions.is_empty() {
            return None;
        }
        let specifiers = ArenaVec::from_iter_in(
            functions.keys().map(|function_name| {
                let js_name = function_name.to_case(Case::Camel);
                ImportDeclarationSpecifier::new_import_specifier(
                    SPAN,
                    ModuleExportName::new_identifier_name(
                        SPAN,
                        Ident::from_str_in(function_name, self),
                        self,
                    ),
                    BindingIdentifier::new(SPAN, Ident::from_str_in(&js_name, self), self),
                    ImportOrExportKind::Value,
                    self,
                )
            }),
            self,
        );
        let import = Statement::new_import_declaration(
            SPAN,
            Some(specifiers),
            StringLiteral::new(SPAN, Str::from_str_in(import_path, self), None, self),
            None,
            None,
            ImportOrExportKind::Value,
            self,
        );
        Some(ArenaVec::from_array_in([import], self))
    }
}
