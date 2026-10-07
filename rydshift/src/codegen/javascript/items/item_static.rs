use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::registry::{SymbolId, SymbolInfo};
use convert_case::{Case, Casing};
use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
    BindingPattern, Declaration, Ident, Statement, VariableDeclarationKind, VariableDeclarator,
};
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    pub(crate) fn generate_static(&self, id: SymbolId) -> Option<ArenaVec<'a, Statement<'a>>> {
        let SymbolInfo::Static {
            name,
            ty,
            is_mutable,
        } = self.module.symbol_table.get(id)?
        else {
            return None;
        };
        let js_name = name.to_case(Case::Camel);
        let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
        let span = self.jsdoc(&[format!("@type {{{}}}", type_compiler.compile(ty))]);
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
                    Ident::from_str_in(&js_name, self),
                    self,
                ),
                None,
                if *is_mutable {
                    None
                } else {
                    Some(self.undefined_expr())
                },
                false,
                self,
            )],
            false,
            self,
        );
        Some(ArenaVec::from_array_in(
            [Statement::new_export_declaration(span, declaration, self)],
            self,
        ))
    }
}
