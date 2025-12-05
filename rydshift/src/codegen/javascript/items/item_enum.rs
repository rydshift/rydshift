use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::semantic::{EnumVariant, SymbolInfo};
use swc_core::common::Span;
use swc_core::ecma::ast::{EmptyStmt, ModuleItem, Stmt};

impl<'a, 'id> JsCodegen<'a, 'id> {
    pub(crate) fn generate_enum(&self, id: crate::semantic::SymbolId) -> Option<Vec<ModuleItem>> {
        let info = self.module.symbol_table.get(id)?;
        match info {
            SymbolInfo::Enum {
                name,
                variants,
                generics,
                inherent_methods: _,
                implemented_traits: _,
            } => {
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

                // Check if any variant has data
                let has_data = variants.iter().any(|(_, variant)| match variant {
                    EnumVariant::Unit => false,
                    EnumVariant::Tuple(fields) => !fields.is_empty(),
                    EnumVariant::Struct(fields) => !fields.is_empty(),
                });

                if has_data {
                    // Generate discriminated union type for JSDoc
                    // @typedef {{ tag: "Variant1" } | { tag: "Variant2", 0: number }} EnumName
                    let variant_types: Vec<String> = variants
                        .iter()
                        .map(|(variant_name, variant)| {
                            let mut props = vec![format!("tag: \"{}\"", variant_name)];

                            match variant {
                                EnumVariant::Unit => {}
                                EnumVariant::Tuple(fields) => {
                                    for (idx, field_type) in fields.iter().enumerate() {
                                        let type_str = type_compiler.compile(field_type);
                                        props.push(format!("{}: {}", idx, type_str));
                                    }
                                }
                                EnumVariant::Struct(fields) => {
                                    for (field_name, field_type) in fields {
                                        let type_str = type_compiler.compile(field_type);
                                        props.push(format!("{}: {}", field_name, type_str));
                                    }
                                }
                            }

                            format!("{{ {} }}", props.join(", "))
                        })
                        .collect();

                    let union_type = variant_types.join(" | ");
                    jsdoc_lines.push(format!("@typedef {{{}}} {}", union_type, name));
                } else {
                    // Simple enum - generate string literal union
                    let variant_strs: Vec<String> = variants
                        .keys()
                        .map(|variant_name| format!("\"{}\"", variant_name))
                        .collect();

                    let union_type = variant_strs.join(" | ");
                    jsdoc_lines.push(format!("@typedef {{{}}} {}", union_type, name));
                }

                // Attach JSDoc comment to empty statement (no runtime code)
                // impl blocks will create the namespace if methods are needed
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
