pub mod items;
pub mod types;
pub mod expressions;
pub mod statements;

use crate::semantic as ir;
use swc_ecma_ast::Module;

pub struct Codegen<'a, 'id> {
    pub module: &'a ir::Module<'id>,
}

impl<'a, 'id> Codegen<'a, 'id> {
    pub fn new(module: &'a ir::Module<'id>) -> Self {
        Self { module }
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
