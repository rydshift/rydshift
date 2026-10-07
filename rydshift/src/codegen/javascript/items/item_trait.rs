use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::registry::SymbolInfo;
use convert_case::{Case, Casing};
use oxc_allocator::ArenaVec;
use oxc_ast::ast::Statement;

impl<'a> JsCodegen<'a> {
    pub(crate) fn generate_trait(
        &self,
        id: crate::registry::SymbolId,
    ) -> Option<ArenaVec<'a, Statement<'a>>> {
        match self.module.symbol_table.get(id)? {
            SymbolInfo::Trait {
                name,
                generics,
                associated_types,
                method_signatures,
                ..
            } => {
                let type_compiler = TypeCompiler::with_associated_types(associated_types);
                let mut jsdoc_lines = Vec::new();
                for generic in generics {
                    if let Some(constraint) = type_compiler.compile_trait_bounds(&generic.bounds) {
                        jsdoc_lines.push(format!("@template {{{}}} {}", constraint, generic.name));
                    } else {
                        jsdoc_lines.push(format!("@template {}", generic.name));
                    }
                }
                jsdoc_lines.push(format!("@typedef {{Object}} {}", name));
                for associated_type_name in associated_types {
                    jsdoc_lines.push(format!("@property {{unknown}} [{}]", associated_type_name));
                }
                for (method_name, signature) in method_signatures {
                    let parameters: Vec<String> = signature
                        .param_names
                        .iter()
                        .zip(signature.param_types.iter())
                        .filter(|(name, _)| *name != "self")
                        .map(|(parameter_name, parameter_type)| {
                            let js_name = if parameter_name.starts_with('_') {
                                parameter_name.clone()
                            } else {
                                parameter_name.to_case(Case::Camel)
                            };
                            format!("{}: {}", js_name, type_compiler.compile(parameter_type))
                        })
                        .collect();
                    jsdoc_lines.push(format!(
                        "@property {{function({}): {}}} {}",
                        parameters.join(", "),
                        type_compiler.compile(&signature.return_type),
                        method_name.to_case(Case::Camel)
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
