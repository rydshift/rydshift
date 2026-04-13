use super::JsCodegen;
use crate::codegen::Codegen;
use convert_case::{Case, Casing};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{Decl, ExportDecl, Ident, ModuleDecl, ModuleItem, Pat, VarDeclarator};

impl<'a> JsCodegen<'a> {
    pub(crate) fn generate_const(
        &self,
        name: &str,
        value: &crate::semantic::ResolvedExpression,
    ) -> Option<Vec<ModuleItem>> {
        // Generate the value expression
        let value_expr = self.compile_expr(value);

        // Convert name to UPPER_SNAKE_CASE for TypeScript constants
        let const_name = name.to_case(Case::UpperSnake);

        // Create const declaration: export const CONST_NAME = value;
        let var_decl = swc_core::ecma::ast::VarDecl {
            span: DUMMY_SP,
            kind: swc_core::ecma::ast::VarDeclKind::Const,
            declare: false,
            decls: vec![VarDeclarator {
                span: DUMMY_SP,
                name: Pat::Ident(swc_core::ecma::ast::BindingIdent {
                    id: Ident::new(const_name.into(), DUMMY_SP, SyntaxContext::empty()),
                    type_ann: None,
                }),
                init: Some(Box::new(value_expr)),
                definite: false,
            }],
            ctxt: SyntaxContext::empty(),
        };

        Some(vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
            ExportDecl {
                span: DUMMY_SP,
                decl: Decl::Var(Box::new(var_decl)),
            },
        ))])
    }
}
