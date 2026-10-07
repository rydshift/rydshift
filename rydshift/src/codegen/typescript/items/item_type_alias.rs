//! Type alias code generation.

use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{SymbolId, SymbolInfo};
use oxc_allocator::{ArenaVec, GetAllocator};
use oxc_ast::ast::{BindingIdentifier, Declaration, Ident, Statement};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_type_alias(&self, id: SymbolId) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::TypeAlias { name, target } = self.module.symbol_table.get(id)? else {
            return None;
        };

        let type_compiler = TypeCompiler::with_shim_tracker(self.allocator(), self.shim_tracker());
        let declaration = Declaration::new_ts_type_alias_declaration(
            SPAN,
            BindingIdentifier::new(SPAN, Ident::from_str_in(name, self), self),
            None,
            type_compiler.compile(target),
            false,
            self,
        );

        Some(ArenaVec::from_array_in(
            [Statement::new_export_declaration(SPAN, declaration, self)],
            self,
        ))
    }
}
