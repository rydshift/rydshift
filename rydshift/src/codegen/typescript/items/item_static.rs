use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{SymbolId, SymbolInfo};
use convert_case::{Case, Casing};
use oxc_allocator::{ArenaVec, GetAllocator};
use oxc_ast::ast::{
    BindingPattern, Declaration, Ident, Statement, TSTypeAnnotation, VariableDeclarationKind,
    VariableDeclarator,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_static(&self, id: SymbolId) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::Static {
            name,
            ty,
            is_mutable,
        } = self.module.symbol_table.get(id)?
        else {
            return None;
        };

        let ts_name = name.to_case(Case::Camel);
        let type_compiler = TypeCompiler::with_shim_tracker(self.allocator(), self.shim_tracker());
        let declaration = Declaration::new_variable_declaration(
            SPAN,
            if *is_mutable {
                VariableDeclarationKind::Let
            } else {
                VariableDeclarationKind::Const
            },
            [VariableDeclarator::new(
                SPAN,
                BindingPattern::new_binding_identifier(
                    SPAN,
                    Ident::from_str_in(&ts_name, self),
                    self,
                ),
                Some(TSTypeAnnotation::boxed(
                    SPAN,
                    type_compiler.compile(ty),
                    self,
                )),
                None,
                false,
                self,
            )],
            true,
            self,
        );

        Some(ArenaVec::from_array_in(
            [Statement::new_export_declaration(SPAN, declaration, self)],
            self,
        ))
    }
}
