use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::registry::SymbolInfo;
use convert_case::{Case, Casing};
use swc_core::common::Span;
use swc_core::ecma::ast::{EmptyStmt, ModuleItem, Stmt};

impl<'a> JsCodegen<'a> {
    pub(crate) fn generate_trait(&self, id: crate::registry::SymbolId) -> Option<Vec<ModuleItem>> {
        let info = self.module.symbol_table.get(id)?;
        match info {
            SymbolInfo::Trait {
                name,
                generics,
                associated_types,
                method_signatures,
                ..
            } => {
                let type_compiler = TypeCompiler::with_associated_types(associated_types);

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

                // @typedef {Object} TraitName
                jsdoc_lines.push(format!("@typedef {{Object}} {}", name));

                // @property for associated types (optional unknown)
                for assoc_type_name in associated_types {
                    jsdoc_lines.push(format!("@property {{unknown}} [{}]", assoc_type_name));
                }

                // @property for method signatures
                for (method_name, signature) in method_signatures {
                    let ts_method_name = method_name.to_case(Case::Camel);

                    // Generate parameter types, skipping 'self'
                    let params: Vec<String> = signature
                        .param_names
                        .iter()
                        .zip(signature.param_types.iter())
                        .filter(|(name, _)| *name != "self")
                        .map(|(param_name, param_type)| {
                            let ts_name = if param_name.starts_with('_') {
                                param_name.clone()
                            } else {
                                param_name.to_case(Case::Camel)
                            };
                            let type_str = type_compiler.compile(param_type);
                            format!("{}: {}", ts_name, type_str)
                        })
                        .collect();

                    let return_type_str = type_compiler.compile(&signature.return_type);
                    jsdoc_lines.push(format!(
                        "@property {{function({}): {}}} {}",
                        params.join(", "),
                        return_type_str,
                        ts_method_name
                    ));
                }

                // Attach JSDoc comment to empty statement (no runtime code)
                // Traits are purely type-level in JavaScript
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
