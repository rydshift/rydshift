use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::semantic::SymbolInfo;
use convert_case::{Case, Casing};
use swc_core::common::Span;
use swc_core::ecma::ast::{EmptyStmt, ModuleItem, Stmt};

impl<'a, 'id> JsCodegen<'a, 'id> {
    pub(crate) fn generate_struct(&self, id: crate::semantic::SymbolId) -> Option<Vec<ModuleItem>> {
        let info = self.module.symbol_table.get(id)?;
        match info {
            SymbolInfo::Struct {
                name,
                fields,
                generics,
                inherent_methods: _,
                implemented_traits: _,
            } => {
                // Unit structs (no fields) - just emit empty statement
                // impl blocks will create the namespace if needed
                if fields.is_empty() {
                    return None;
                }

                // Regular structs with fields become JSDoc @typedef comments
                let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());

                // Build JSDoc lines
                let mut jsdoc_lines = Vec::new();

                // @template lines for generics
                for generic in generics {
                    if let Some(constraint) = type_compiler.compile_trait_bounds(&generic.bounds) {
                        jsdoc_lines.push(format!("@template {{{}}} {}", constraint, generic.name));
                    } else {
                        jsdoc_lines.push(format!("@template {}", generic.name));
                    }
                }

                // @typedef {Object} StructName
                jsdoc_lines.push(format!("@typedef {{Object}} {}", name));

                // @property lines for fields
                for (field_name, field_type) in fields {
                    let ts_name = field_name.to_case(Case::Camel);
                    let type_str = type_compiler.compile(field_type);
                    jsdoc_lines.push(format!("@property {{{}}} {}", type_str, ts_name));
                }

                // Attach JSDoc comment to empty statement (no runtime code)
                let comment_pos = self.next_comment_pos();
                self.attach_jsdoc(comment_pos, jsdoc_lines);

                Some(vec![ModuleItem::Stmt(Stmt::Empty(EmptyStmt {
                    span: Span::new(comment_pos, comment_pos),
                }))])
            }
            _ => None,
        }
    }
}
