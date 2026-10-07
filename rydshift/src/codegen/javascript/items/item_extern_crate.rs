//! Extern crate code generation.

use super::JsCodegen;
use crate::registry::{SymbolId, SymbolInfo};
use oxc_allocator::ArenaVec;
use oxc_ast::ast::Statement;

impl<'a> JsCodegen<'a> {
    pub(crate) fn generate_extern_crate(
        &self,
        id: SymbolId,
    ) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::ExternCrate { name, alias } = self.module.symbol_table.get(id)? else {
            return None;
        };
        let comment = if let Some(alias) = alias {
            format!("@external {} (aliased as {})", name, alias)
        } else {
            format!("@external {}", name)
        };
        let span = self.jsdoc(&[comment]);

        Some(ArenaVec::from_array_in(
            [Statement::new_empty_statement(span, self)],
            self,
        ))
    }
}
