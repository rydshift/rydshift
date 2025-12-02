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
