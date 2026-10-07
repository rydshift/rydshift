//! Trait alias code generation.

use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{SymbolId, SymbolInfo};
use oxc_allocator::{ArenaVec, GetAllocator};
use oxc_ast::ast::{
    BindingIdentifier, Declaration, Ident, Statement, TSType, TSTypeParameter,
    TSTypeParameterDeclaration,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_trait_alias(&self, id: SymbolId) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::TraitAlias {
            name,
            bounds,
            generics,
        } = self.module.symbol_table.get(id)?
        else {
            return None;
        };

        let type_compiler = TypeCompiler::with_shim_tracker(self.allocator(), self.shim_tracker());
        let type_parameters = if generics.is_empty() {
            None
        } else {
            Some(TSTypeParameterDeclaration::boxed(
                SPAN,
                ArenaVec::from_iter_in(
                    generics.iter().map(|generic| {
                        TSTypeParameter::new(
                            SPAN,
                            BindingIdentifier::new(
                                SPAN,
                                Ident::from_str_in(&generic.name, self),
                                self,
                            ),
                            type_compiler.compile_trait_bounds(&generic.bounds),
                            None,
                            false,
                            false,
                            false,
                            self,
                        )
                    }),
                    self,
                ),
                self,
            ))
        };

        let mut compiled_bounds = ArenaVec::from_iter_in(
            bounds.iter().map(|bound| type_compiler.compile(bound)),
            self,
        );
        let type_annotation = if compiled_bounds.is_empty() {
            TSType::new_ts_unknown_keyword(SPAN, self)
        } else if compiled_bounds.len() == 1 {
            match compiled_bounds.pop() {
                Some(bound) => bound,
                None => TSType::new_ts_unknown_keyword(SPAN, self),
            }
        } else {
            TSType::new_ts_intersection_type(SPAN, compiled_bounds, self)
        };
        let declaration = Declaration::new_ts_type_alias_declaration(
            SPAN,
            BindingIdentifier::new(SPAN, Ident::from_str_in(name, self), self),
            type_parameters,
            type_annotation,
            false,
            self,
        );

        Some(ArenaVec::from_array_in(
            [Statement::new_export_declaration(SPAN, declaration, self)],
            self,
        ))
    }
}
