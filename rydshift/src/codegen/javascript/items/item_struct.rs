use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::registry::SymbolInfo;
use convert_case::{Case, Casing};
use oxc_allocator::ArenaVec;
use oxc_ast::ast::Statement;

impl<'a> JsCodegen<'a> {
    pub(crate) fn generate_struct(
        &self,
        id: crate::registry::SymbolId,
    ) -> Option<ArenaVec<'a, Statement<'a>>> {
        match self.module.symbol_table.get(id)? {
            SymbolInfo::Struct {
                name,
                fields,
                generics,
                ..
            } => {
                if fields.is_empty() {
                    return None;
                }
                let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
                let mut jsdoc_lines = Vec::new();
                for generic in generics {
                    if let Some(constraint) = type_compiler.compile_trait_bounds(&generic.bounds) {
                        jsdoc_lines.push(format!("@template {{{}}} {}", constraint, generic.name));
                    } else {
                        jsdoc_lines.push(format!("@template {}", generic.name));
                    }
                }
                jsdoc_lines.push(format!("@typedef {{Object}} {}", name));
                for (field_name, field_type) in fields {
                    jsdoc_lines.push(format!(
                        "@property {{{}}} {}",
                        type_compiler.compile(field_type),
                        field_name.to_case(Case::Camel)
                    ));
                }
                let span = self.jsdoc(&jsdoc_lines);
                Some(ArenaVec::from_array_in(
                    [Statement::new_empty_statement(span, self)],
                    self,
                ))
            }
            _ => None,
        }
    }
}
