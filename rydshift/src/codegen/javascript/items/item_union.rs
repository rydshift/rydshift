//! Union code generation - generates JSDoc @typedef for Rust unions
//!
//! Rust unions are C-style unions where all fields share the same memory location.
//! We generate a tagged/discriminated union type in JSDoc for type safety:
//!
//! Rust: `union MyUnion { i: i32, f: f32 }`
//! JavaScript:
//! ```javascript
//! /**
//!  * @typedef {{ tag: "i", value: number } | { tag: "f", value: number }} MyUnion
//!  */
//! ```

use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::semantic::{SymbolId, SymbolInfo};
use convert_case::{Case, Casing};
use swc_core::common::Span;
use swc_core::ecma::ast::{EmptyStmt, ModuleItem, Stmt};

impl<'a, 'id> JsCodegen<'a, 'id> {
    /// Generate JSDoc @typedef for union.
    ///
    /// Converts Rust union to a JSDoc discriminated union type
    /// where each field becomes a variant with `tag` and `value` properties.
    pub(crate) fn generate_union(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        let info = self.module.symbol_table.get(id)?;

        let SymbolInfo::Union {
            name,
            fields,
            generics,
            ..
        } = info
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

        // Generate discriminated union type
        let variant_types: Vec<String> = fields
            .iter()
            .map(|(field_name, field_type)| {
                let ts_field_name = field_name.to_case(Case::Camel);
                let type_str = type_compiler.compile(field_type);
                format!("{{ tag: \"{}\", value: {} }}", ts_field_name, type_str)
            })
            .collect();

        let union_type = variant_types.join(" | ");
        jsdoc_lines.push(format!("@typedef {{{}}} {}", union_type, name));

        let comment_pos = self.next_comment_pos();
        self.attach_jsdoc(comment_pos, jsdoc_lines);

        Some(vec![ModuleItem::Stmt(Stmt::Empty(EmptyStmt {
            span: Span::new(comment_pos, comment_pos),
        }))])
    }
}
