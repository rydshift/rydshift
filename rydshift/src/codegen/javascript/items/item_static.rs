use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::semantic::{SymbolId, SymbolInfo};
use convert_case::{Case, Casing};
use swc_core::common::{BytePos, DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    Decl, Ident, ModuleDecl, ModuleItem, VarDecl, VarDeclKind, VarDeclarator,
};

impl<'a, 'id> JsCodegen<'a, 'id> {
    pub(crate) fn generate_static(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        let symbol = self.module.symbol_table.get(id)?;

        if let SymbolInfo::Static {
            name,
            ty,
            is_mutable,
        } = symbol
        {
            // Convert name to camelCase for JavaScript
            let js_name = name.to_case(Case::Camel);

            // Generate JSDoc type annotation
            let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
            let jsdoc_type = type_compiler.compile(ty);

            // Attach JSDoc comment: /** @type {Type} */
            let comment_pos = self.next_comment_pos();
            self.attach_jsdoc(comment_pos, vec![format!("@type {{{}}}", jsdoc_type)]);

            // Generate: let name; or const name;
            // In JavaScript, we can't use `declare` - that's TypeScript-specific
            // For statics, we generate an uninitialized variable
            let var_decl = VarDecl {
                span: swc_core::common::Span::new(comment_pos, BytePos(comment_pos.0 + 1)),
                kind: if *is_mutable {
                    VarDeclKind::Let
                } else {
                    VarDeclKind::Const
                },
                declare: false,
                decls: vec![VarDeclarator {
                    span: DUMMY_SP,
                    name: swc_core::ecma::ast::Pat::Ident(swc_core::ecma::ast::BindingIdent {
                        id: Ident::new(js_name.into(), DUMMY_SP, SyntaxContext::empty()),
                        type_ann: None,
                    }),
                    // For const, we need an initializer - use undefined
                    init: if *is_mutable {
                        None
                    } else {
                        Some(Box::new(self.undefined_expr()))
                    },
                    definite: false,
                }],
                ctxt: SyntaxContext::empty(),
            };

            Some(vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(
                swc_core::ecma::ast::ExportDecl {
                    span: DUMMY_SP,
                    decl: Decl::Var(Box::new(var_decl)),
                },
            ))])
        } else {
            None
        }
    }
}
