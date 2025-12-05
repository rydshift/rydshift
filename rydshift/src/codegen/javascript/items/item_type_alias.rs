//! Type alias code generation - generates JSDoc @typedef from Rust type aliases

use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::semantic::{SymbolId, SymbolInfo};
use swc_core::common::Span;
use swc_core::ecma::ast::{EmptyStmt, ModuleItem, Stmt};

impl<'a, 'id> JsCodegen<'a, 'id> {
    /// Generate a JSDoc @typedef from a Rust type alias
    /// e.g., `type UserId = u128;` -> `/** @typedef {bigint} UserId */`
    pub(crate) fn generate_type_alias(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        let symbol = self.module.symbol_table.get(id)?;

        let SymbolInfo::TypeAlias { name, target } = symbol else {
            return None;
        };

        let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
        let type_str = type_compiler.compile(target);

        // Build JSDoc @typedef
        let jsdoc_lines = vec![format!("@typedef {{{}}} {}", type_str, name)];

        // Attach JSDoc comment to an empty statement
        // This emits just: /** @typedef {bigint} UserId */
        // without any runtime code
        let comment_pos = self.next_comment_pos();
        self.attach_jsdoc(comment_pos, jsdoc_lines);

        Some(vec![ModuleItem::Stmt(Stmt::Empty(EmptyStmt {
            span: Span::new(comment_pos, comment_pos),
        }))])
    }
}
