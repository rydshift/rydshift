//! Trait alias code generation - generates JSDoc @typedef for Rust trait aliases
//!
//! Rust: `trait Foo = Bar + Baz;`
//! JavaScript: `/** @typedef {Bar & Baz} Foo */`

use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::semantic::{SymbolId, SymbolInfo};
use swc_core::common::Span;
use swc_core::ecma::ast::{EmptyStmt, ModuleItem, Stmt};

impl<'a, 'id> JsCodegen<'a, 'id> {
    /// Generate JSDoc @typedef for trait alias.
    ///
    /// Converts Rust trait alias `trait Foo = Bar + Baz;` to JSDoc
    /// intersection type `/** @typedef {Bar & Baz} Foo */`.
    pub(crate) fn generate_trait_alias(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        let symbol = self.module.symbol_table.get(id)?;

        let SymbolInfo::TraitAlias {
            name,
            bounds,
            generics,
        } = symbol
        else {
            return None;
        };

        let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());

        let mut jsdoc_lines = Vec::new();

        // @template lines for generics
        for generic in generics {
            if let Some(constraint) = type_compiler.compile_trait_bounds(&generic.bounds) {
                jsdoc_lines.push(format!("@template {{{}}} {}", constraint, generic.name));
            } else {
                jsdoc_lines.push(format!("@template {}", generic.name));
            }
        }

        // Compile bounds to intersection type string
        let bound_strs: Vec<String> = bounds.iter().map(|b| type_compiler.compile(b)).collect();

        let type_str = if bound_strs.is_empty() {
            "unknown".to_string()
        } else {
            bound_strs.join(" & ")
        };

        jsdoc_lines.push(format!("@typedef {{{}}} {}", type_str, name));

        let comment_pos = self.next_comment_pos();
        self.attach_jsdoc(comment_pos, jsdoc_lines);

        Some(vec![ModuleItem::Stmt(Stmt::Empty(EmptyStmt {
            span: Span::new(comment_pos, comment_pos),
        }))])
    }
}
