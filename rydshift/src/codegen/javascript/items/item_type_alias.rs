//! Type alias code generation for JSDoc.

use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::registry::{SymbolId, SymbolInfo};
use oxc_allocator::ArenaVec;
use oxc_ast::ast::Statement;

impl<'a> JsCodegen<'a> {
    pub(crate) fn generate_type_alias(&self, id: SymbolId) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::TypeAlias { name, target } = self.module.symbol_table.get(id)? else {
            return None;
        };
        let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
        let jsdoc_lines = [format!(
            "@typedef {{{}}} {}",
            type_compiler.compile(target),
            name
        )];
        let span = self.jsdoc(&jsdoc_lines);
        Some(ArenaVec::from_array_in(
            [Statement::new_empty_statement(span, self)],
            self,
        ))
    }
}
