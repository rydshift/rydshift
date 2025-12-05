//! Type alias code generation - generates TypeScript type aliases from Rust type aliases

use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::semantic::{SymbolId, SymbolInfo};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{Decl, ExportDecl, Ident, ModuleDecl, ModuleItem, TsTypeAliasDecl};

impl<'a, 'id> TsCodegen<'a, 'id> {
    /// Generate a TypeScript type alias from a Rust type alias
    /// e.g., `type UserId = u128;` -> `export type UserId = bigint;`
    pub(crate) fn generate_type_alias(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        let symbol = self.module.symbol_table.get(id)?;

        let SymbolInfo::TypeAlias { name, target } = symbol else {
            return None;
        };

        let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
        let ts_type = type_compiler.compile(target);

        let type_alias = TsTypeAliasDecl {
            span: DUMMY_SP,
            declare: false,
            id: Ident::new(name.clone().into(), DUMMY_SP, SyntaxContext::empty()),
            type_params: None,
            type_ann: Box::new(ts_type),
        };

        Some(vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
            ExportDecl {
                span: DUMMY_SP,
                decl: Decl::TsTypeAlias(Box::new(type_alias)),
            },
        ))])
    }
}
