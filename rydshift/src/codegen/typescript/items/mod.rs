//! Item code generation for functions, structs, enums, and related declarations.

mod item_const;
mod item_enum;
mod item_extern_crate;
mod item_foreign_mod;
mod item_function;
mod item_impl;
mod item_module;
mod item_static;
mod item_struct;
mod item_trait;
mod item_trait_alias;
mod item_type_alias;
mod item_union;
mod item_wasm_bindgen;

use super::TsCodegen;
use crate::semantic::{ResolvedItem, ResolvedPattern};
use convert_case::{Case, Casing};
use oxc_allocator::ArenaVec;
use oxc_ast::ast::Ident;
use oxc_ast::ast::{Expression, Statement, VariableDeclarationKind, VariableDeclarator};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_item(&self, item: &ResolvedItem) -> Option<ArenaVec<'a, Statement<'a>>> {
        match item {
            ResolvedItem::Function { id, body } => self.generate_function(*id, body),
            ResolvedItem::Struct { id } => self.generate_struct(*id),
            ResolvedItem::Enum { id } => self.generate_enum(*id),
            ResolvedItem::Impl { type_id, items, .. } => self.generate_impl(*type_id, items),
            ResolvedItem::Const { name, value, .. } => self.generate_const(name, value),
            ResolvedItem::Module { id, items } => self.generate_module(*id, items),
            ResolvedItem::Static { id } => self.generate_static(*id),
            ResolvedItem::TypeAlias { id } => self.generate_type_alias(*id),
            ResolvedItem::Trait { id } => self.generate_trait(*id),
            ResolvedItem::ExternCrate { id } => self.generate_extern_crate(*id),
            ResolvedItem::TraitAlias { id } => self.generate_trait_alias(*id),
            ResolvedItem::Union { id } => self.generate_union(*id),
            ResolvedItem::ForeignModule { id } => self.generate_foreign_module(*id),
            ResolvedItem::WasmBindgenModule { id } => self.generate_wasm_bindgen_module(*id),
            ResolvedItem::Use { .. } | ResolvedItem::Unknown { .. } => None,
        }
    }

    /// Generates destructuring declarations for function parameters with patterns.
    pub(crate) fn generate_destructuring_statements(
        &self,
        param_names: &[String],
        param_patterns: &[Option<ResolvedPattern>],
    ) -> ArenaVec<'a, Statement<'a>> {
        let statements =
            param_names
                .iter()
                .zip(param_patterns)
                .filter_map(|(param_name, pattern)| {
                    let pattern = pattern.as_ref()?;
                    let destructuring_pattern = self.pattern_to_destructuring_pat(pattern)?;
                    let ts_param_name = if param_name.starts_with('_') {
                        param_name.clone()
                    } else {
                        param_name.to_case(Case::Camel)
                    };

                    Some(Statement::new_variable_declaration(
                        SPAN,
                        VariableDeclarationKind::Const,
                        [VariableDeclarator::new(
                            SPAN,
                            destructuring_pattern,
                            self.pattern_type_annotation(pattern),
                            Some(Expression::new_identifier(
                                SPAN,
                                Ident::from_str_in(&ts_param_name, self),
                                self,
                            )),
                            false,
                            self,
                        )],
                        false,
                        self,
                    ))
                });
        ArenaVec::from_iter_in(statements, self)
    }
}
