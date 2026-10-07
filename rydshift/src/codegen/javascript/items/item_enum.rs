use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::registry::{EnumVariant, SymbolInfo};
use oxc_allocator::ArenaVec;
use oxc_ast::ast::Statement;

impl<'a> JsCodegen<'a> {
    pub(crate) fn generate_enum(
        &self,
        id: crate::registry::SymbolId,
    ) -> Option<ArenaVec<'a, Statement<'a>>> {
        match self.module.symbol_table.get(id)? {
            SymbolInfo::Enum {
                name,
                variants,
                generics,
                inherent_methods: _,
                implemented_traits: _,
            } => {
                let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
                let mut jsdoc_lines = Vec::new();

                for generic in generics {
                    if let Some(constraint) = type_compiler.compile_trait_bounds(&generic.bounds) {
                        jsdoc_lines.push(format!("@template {{{}}} {}", constraint, generic.name));
                    } else {
                        jsdoc_lines.push(format!("@template {}", generic.name));
                    }
                }

                let has_data = variants.iter().any(|(_, variant)| match variant {
                    EnumVariant::Unit => false,
                    EnumVariant::Tuple(fields) => !fields.is_empty(),
                    EnumVariant::Struct(fields) => !fields.is_empty(),
                });
                if has_data {
                    let variant_types: Vec<String> = variants
                        .iter()
                        .map(|(variant_name, variant)| {
                            let mut properties = vec![format!("tag: \"{}\"", variant_name)];
                            match variant {
                                EnumVariant::Unit => {}
                                EnumVariant::Tuple(fields) => {
                                    for (index, field_type) in fields.iter().enumerate() {
                                        properties.push(format!(
                                            "{}: {}",
                                            index,
                                            type_compiler.compile(field_type)
                                        ));
                                    }
                                }
                                EnumVariant::Struct(fields) => {
                                    for (field_name, field_type) in fields {
                                        properties.push(format!(
                                            "{}: {}",
                                            field_name,
                                            type_compiler.compile(field_type)
                                        ));
                                    }
                                }
                            }
                            format!("{{ {} }}", properties.join(", "))
                        })
                        .collect();
                    jsdoc_lines.push(format!(
                        "@typedef {{{}}} {}",
                        variant_types.join(" | "),
                        name
                    ));
                } else {
                    let variant_types: Vec<String> = variants
                        .keys()
                        .map(|variant_name| format!("\"{}\"", variant_name))
                        .collect();
                    jsdoc_lines.push(format!(
                        "@typedef {{{}}} {}",
                        variant_types.join(" | "),
                        name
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
