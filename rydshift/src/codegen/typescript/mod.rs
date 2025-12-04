pub mod block;
pub mod expressions;
pub mod items;
pub mod pattern;
pub mod shim_tracker;
pub mod statements;
pub mod types;

use crate::semantic as ir;
use shim_tracker::ShimTracker;
use std::cell::Cell;
use swc_common::{DUMMY_SP, SyntaxContext};
use swc_ecma_ast::{
    Ident, ImportDecl, ImportNamedSpecifier, ImportPhase, ImportSpecifier, Module, ModuleDecl,
    ModuleItem, Str,
};

pub struct TsCodegen<'a, 'id> {
    pub module: &'a ir::Module<'id>,
    /// Counter for generating unique wildcard names
    wildcard_counter: Cell<u32>,
    /// Counter for generating unique try variable names (for ? operator)
    try_counter: Cell<u32>,
    /// Tracks which @mirror/typescript shim types are used
    shim_tracker: ShimTracker,
}

impl<'a, 'id> TsCodegen<'a, 'id> {
    pub fn new(module: &'a ir::Module<'id>) -> Self {
        Self {
            module,
            wildcard_counter: Cell::new(0),
            try_counter: Cell::new(0),
            shim_tracker: ShimTracker::new(),
        }
    }

    /// Get a reference to the shim tracker
    pub fn shim_tracker(&self) -> &ShimTracker {
        &self.shim_tracker
    }

    /// Escapes TypeScript/JavaScript reserved words
    pub(crate) fn escape_reserved_word(&self, name: &str) -> String {
        match name {
            // Special case: "new" becomes "make" (more idiomatic)
            "new" => "make".to_string(),
            // Other keywords get underscore suffix
            "delete" | "typeof" | "void" | "in" | "instanceof" | "this" | "super" | "class"
            | "extends" | "const" | "let" | "var" | "function" | "return" | "if" | "else"
            | "for" | "while" | "do" | "switch" | "case" | "break" | "continue" | "default"
            | "throw" | "try" | "catch" | "finally" | "with" | "yield" | "async" | "await"
            | "import" | "export" | "static" | "public" | "private" | "protected"
            | "implements" | "interface" | "package" | "enum" | "null" | "true" | "false"
            | "undefined" | "debugger" => {
                format!("{}_", name)
            }
            _ => name.to_string(),
        }
    }

    /// Generate a unique wildcard name to avoid redeclaration errors
    pub(crate) fn unique_wildcard(&self) -> String {
        let id = self.wildcard_counter.get();
        self.wildcard_counter.set(id + 1);
        format!("_{}", id)
    }

    /// Generate a unique try variable name for the ? operator
    pub(crate) fn unique_try(&self) -> String {
        let id = self.try_counter.get();
        self.try_counter.set(id + 1);
        format!("__try{}", id)
    }

    /// Check if an enum is a "simple" enum (all unit variants)
    /// Simple enums are compiled to string literal unions in TypeScript
    pub(crate) fn is_simple_enum(&self, enum_name: &str) -> bool {
        // Look up the enum in the symbol table
        for (_, info) in self.module.symbol_table.iter() {
            if let ir::SymbolInfo::Enum { name, variants, .. } = info
                && name == enum_name
            {
                // Check if all variants are unit variants
                return variants
                    .values()
                    .all(|v| matches!(v, ir::EnumVariant::Unit));
            }
        }
        // If we can't find the enum, assume it's complex to be safe
        false
    }

    pub fn generate(&self) -> Module {
        let mut body = Vec::new();

        // Generate import statements from module.imports (use statements)
        // These are at the top of the file, before other items
        for import_stmt in self.generate_imports() {
            body.push(import_stmt);
        }

        for item in &self.module.items {
            if let Some(module_items) = self.generate_item(item) {
                body.extend(module_items);
            }
        }

        // Prepend import statement if any shim types were used
        if self.shim_tracker.has_any_used() {
            let import = self.generate_shim_import();
            body.insert(0, import);
        }

        Module {
            span: DUMMY_SP,
            body,
            shebang: None,
        }
    }

    /// Generate import statements from the module's use declarations.
    ///
    /// Converts Rust `use` statements to JavaScript/TypeScript imports.
    /// Only generates imports for external modules (not `crate::` paths).
    fn generate_imports(&self) -> Vec<ModuleItem> {
        let mut imports = Vec::new();

        for resolved_import in &self.module.imports {
            // Skip glob imports and internal crate imports
            if resolved_import.is_glob {
                continue;
            }
            if resolved_import.path.first().map(|s| s.as_str()) == Some("crate") {
                continue;
            }

            // Skip std/core imports since they don't map to JS modules
            let first = resolved_import.path.first().map(|s| s.as_str());
            if first == Some("std") || first == Some("core") || first == Some("alloc") {
                continue;
            }

            // Generate import path: convert Rust path to JS module path
            // e.g., ["external", "module", "Item"] -> "external/module"
            if resolved_import.path.len() >= 2 {
                let module_path = resolved_import.path[..resolved_import.path.len() - 1].join("/");

                let import = ModuleItem::ModuleDecl(ModuleDecl::Import(ImportDecl {
                    span: DUMMY_SP,
                    specifiers: vec![ImportSpecifier::Named(ImportNamedSpecifier {
                        span: DUMMY_SP,
                        local: Ident::new(
                            resolved_import.local_name.clone().into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ),
                        imported: None, // Same name
                        is_type_only: false,
                    })],
                    src: Box::new(Str {
                        span: DUMMY_SP,
                        value: module_path.into(),
                        raw: None,
                    }),
                    type_only: false,
                    with: None,
                    phase: ImportPhase::Evaluation,
                }));

                imports.push(import);
            }
        }

        imports
    }

    /// Generate import statement for @mirror/typescript shim types
    fn generate_shim_import(&self) -> ModuleItem {
        let specifiers: Vec<ImportSpecifier> = self
            .shim_tracker
            .get_used_types()
            .into_iter()
            .map(|name| {
                ImportSpecifier::Named(ImportNamedSpecifier {
                    span: DUMMY_SP,
                    local: Ident::new(name.into(), DUMMY_SP, SyntaxContext::empty()),
                    imported: None,
                    is_type_only: false,
                })
            })
            .collect();

        ModuleItem::ModuleDecl(ModuleDecl::Import(ImportDecl {
            span: DUMMY_SP,
            specifiers,
            src: Box::new(Str {
                span: DUMMY_SP,
                value: "@mirror/typescript".into(),
                raw: None,
            }),
            type_only: false,
            with: None,
            phase: ImportPhase::Evaluation,
        }))
    }
}
