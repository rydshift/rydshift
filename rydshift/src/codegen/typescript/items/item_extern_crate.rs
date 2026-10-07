//! Extern crate code generation, which documents external crate dependencies.

use super::TsCodegen;
use crate::registry::{SymbolId, SymbolInfo};
use oxc_allocator::ArenaVec;
use oxc_ast::ast::Statement;

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_extern_crate(
        &self,
        id: SymbolId,
    ) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::ExternCrate { name, alias } = self.module.symbol_table.get(id)? else {
            return None;
        };

        let comment = if let Some(alias) = alias {
            format!("extern crate {name} as {alias}")
        } else {
            format!("extern crate {name}")
        };
        let span = self.line_comment(&comment);

        Some(ArenaVec::from_array_in(
            [Statement::new_empty_statement(span, self)],
            self,
        ))
    }
}
