//! Union code generation for JSDoc.

use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::registry::{SymbolId, SymbolInfo};
use convert_case::{Case, Casing};
use oxc_allocator::ArenaVec;
use oxc_ast::ast::Statement;

impl<'a> JsCodegen<'a> {
    pub(crate) fn generate_union(&self, id: SymbolId) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::Union {
            name,
            fields,
            generics,
            ..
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
        let variant_types: Vec<String> = fields
            .iter()
            .map(|(field_name, field_type)| {
                format!(
                    "{{ tag: \"{}\", value: {} }}",
                    field_name.to_case(Case::Camel),
                    type_compiler.compile(field_type)
                )
            })
            .collect();
        jsdoc_lines.push(format!(
            "@typedef {{{}}} {}",
            variant_types.join(" | "),
            name
        ));
        let span = self.jsdoc(&jsdoc_lines);
        Some(ArenaVec::from_array_in(
            [Statement::new_empty_statement(span, self)],
            self,
        ))
    }
}
