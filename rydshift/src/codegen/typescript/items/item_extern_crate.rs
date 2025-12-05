//! Extern crate code generation - handles extern crate declarations
//!
//! Note: `extern crate` is mostly obsolete with Rust 2018 edition since
//! dependencies are automatically available. We generate a comment documenting
//! the external dependency.

use super::TsCodegen;
use crate::semantic::{SymbolId, SymbolInfo};
use swc_core::common::Span;
use swc_core::ecma::ast::{EmptyStmt, ModuleItem, Stmt};

impl<'a, 'id> TsCodegen<'a, 'id> {
    /// Generate TypeScript for extern crate.
    ///
    /// Generates a comment documenting the external crate dependency.
    /// The types from external crates are resolved through the type registry.
    pub(crate) fn generate_extern_crate(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        let symbol = self.module.symbol_table.get(id)?;

        let SymbolInfo::ExternCrate { name, alias } = symbol else {
            return None;
        };

        // Generate a comment documenting the extern crate
        let comment = if let Some(alias) = alias {
            format!("extern crate {} as {}", name, alias)
        } else {
            format!("extern crate {}", name)
        };

        let comment_pos = self.next_comment_pos();
        self.attach_comment(comment_pos, comment);

        Some(vec![ModuleItem::Stmt(Stmt::Empty(EmptyStmt {
            span: Span::new(comment_pos, comment_pos),
        }))])
    }
}
