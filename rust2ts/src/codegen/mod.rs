pub mod items;
pub mod types;
pub mod expressions;
pub mod statements;

use crate::semantic as ir;
use swc_ecma_ast::Module;
use std::cell::Cell;

pub struct Codegen<'a, 'id> {
    pub module: &'a ir::Module<'id>,
    /// Counter for generating unique wildcard names
    wildcard_counter: Cell<u32>,
}

impl<'a, 'id> Codegen<'a, 'id> {
    pub fn new(module: &'a ir::Module<'id>) -> Self {
        Self {
            module,
            wildcard_counter: Cell::new(0),
        }
    }

    /// Generate a unique wildcard name to avoid redeclaration errors
    pub(crate) fn unique_wildcard(&self) -> String {
        let id = self.wildcard_counter.get();
        self.wildcard_counter.set(id + 1);
        format!("_{}", id)
    }

    /// Check if an enum is a "simple" enum (all unit variants)
    /// Simple enums are compiled to string literal unions in TypeScript
    pub(crate) fn is_simple_enum(&self, enum_name: &str) -> bool {
        // Look up the enum in the symbol table
        for (_, info) in self.module.symbol_table.iter() {
            if let ir::SymbolInfo::Enum { name, variants, .. } = info {
                if name == enum_name {
                    // Check if all variants are unit variants
                    return variants.values().all(|v| matches!(v, ir::EnumVariant::Unit));
                }
            }
        }
        // If we can't find the enum, assume it's complex to be safe
        false
    }

    pub fn generate(&self) -> Module {
        let mut body = Vec::new();
        for item in &self.module.items {
            if let Some(module_items) = self.generate_item(item) {
                 body.extend(module_items);
            }
        }
        
        Module {
            span: swc_common::DUMMY_SP,
            body,
            shebang: None,
        }
    }
}
