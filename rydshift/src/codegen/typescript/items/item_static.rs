use super::TsCodegen;
use crate::registry::{SymbolId, SymbolInfo};
use convert_case::{Case, Casing};
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    Decl, Ident, ModuleDecl, ModuleItem, TsTypeAnn, VarDecl, VarDeclKind, VarDeclarator,
};

impl<'a> TsCodegen<'a> {
    pub(crate) fn generate_static(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        let symbol = self.module.symbol_table.get(id)?;

        if let SymbolInfo::Static {
            name,
            ty,
            is_mutable,
        } = symbol
        {
            // Convert name to camelCase for TypeScript
            let ts_name = name.to_case(Case::Camel);

            // Create type annotation
            let type_compiler = crate::codegen::typescript::types::TypeCompiler::with_shim_tracker(
                self.shim_tracker(),
            );
            let ts_type = type_compiler.compile(ty);

            // Generate: declare const name: Type; for ambient declarations
            // or: let name: Type = undefined as unknown as Type; for mutable statics
            //
            // For Rust statics, we use `declare` for immutable and `let` for mutable
            // This allows them to be filled in at runtime
            let var_decl = VarDecl {
                span: DUMMY_SP,
                kind: if *is_mutable {
                    VarDeclKind::Let
                } else {
                    VarDeclKind::Const
                },
                declare: true, // Use ambient declaration
                decls: vec![VarDeclarator {
                    span: DUMMY_SP,
                    name: swc_core::ecma::ast::Pat::Ident(swc_core::ecma::ast::BindingIdent {
                        id: Ident::new(ts_name.into(), DUMMY_SP, SyntaxContext::empty()),
                        type_ann: Some(Box::new(TsTypeAnn {
                            span: DUMMY_SP,
                            type_ann: Box::new(ts_type),
                        })),
                    }),
                    init: None,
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
