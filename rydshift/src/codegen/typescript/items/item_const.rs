use super::TsCodegen;
use crate::codegen::Codegen;
use convert_case::{Case, Casing};
use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
    BindingPattern, Declaration, Ident, Statement, VariableDeclarationKind, VariableDeclarator,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_const(
        &self,
        name: &str,
        value: &crate::semantic::ResolvedExpression,
    ) -> Option<ArenaVec<'a, Statement<'a>>> {
        let const_name = name.to_case(Case::UpperSnake);
        let declaration = Declaration::new_variable_declaration(
            SPAN,
            VariableDeclarationKind::Const,
            [VariableDeclarator::new(
                SPAN,
                BindingPattern::new_binding_identifier(
                    SPAN,
                    Ident::from_str_in(&const_name, self),
                    self,
                ),
                None,
                Some(self.compile_expr(value)),
                false,
                self,
            )],
            false,
            self,
        );

        Some(ArenaVec::from_array_in(
            [Statement::new_export_declaration(SPAN, declaration, self)],
            self,
        ))
    }
}
