//! Trait alias code generation for JSDoc.

use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::registry::{SymbolId, SymbolInfo};
use oxc_allocator::ArenaVec;
use oxc_ast::ast::Statement;

impl<'a> JsCodegen<'a> {
    pub(crate) fn generate_trait_alias(&self, id: SymbolId) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::TraitAlias {
            name,
            bounds,
            generics,
        } = self.module.symbol_table.get(id)?
        else {
            return None;
        };
        let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
        let mut jsdoc_lines = Vec::new();
        for generic in generics {
            if let Some(constraint) = type_compiler.compile_trait_bounds(&generic.bounds) {
                jsdoc_lines.push(format!("@template {{{}}} {}", constraint, generic.name));
            } else {
                jsdoc_lines.push(format!("@template {}", generic.name));
            }
        }
        let bound_types: Vec<String> = bounds
            .iter()
            .map(|bound| type_compiler.compile(bound))
            .collect();
        let type_string = if bound_types.is_empty() {
            "unknown".to_string()
        } else {
            bound_types.join(" & ")
        };
        jsdoc_lines.push(format!("@typedef {{{}}} {}", type_string, name));
        let span = self.jsdoc(&jsdoc_lines);
        Some(ArenaVec::from_array_in(
            [Statement::new_empty_statement(span, self)],
            self,
        ))
    }
}
