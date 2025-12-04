//! Foreign module code generation - generates stub functions for extern blocks.

use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::semantic::{SymbolId, SymbolInfo};
use convert_case::{Case, Casing};
use swc_common::{SyntaxContext, DUMMY_SP};
use swc_ecma_ast::{
    BlockStmt, Decl, Expr, ExportDecl, ExprOrSpread, FnDecl, Function, Ident, ModuleDecl,
    ModuleItem, NewExpr, Param, Pat, Stmt, Str, ThrowStmt, TsTypeAnn, TsTypeParam, TsTypeParamDecl,
};

impl<'a, 'id> TsCodegen<'a, 'id> {
    /// Generate TypeScript for a foreign module (extern block).
    ///
    /// Creates stub functions that throw "not implemented" errors,
    /// with proper TypeScript type annotations.
    pub(crate) fn generate_foreign_module(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        let symbol = self.module.symbol_table.get(id)?;

        let SymbolInfo::ForeignModule { abi, functions } = symbol
        else {
            return None;
        };

        if functions.is_empty() {
            return None;
        }

        let mut items = Vec::new();
        let type_compiler = TypeCompiler::new();

        for (fn_name, fn_id) in functions {
            if let Some(fn_info) = self.module.symbol_table.get(*fn_id) {
                if let SymbolInfo::Function {
                    signature,
                    generics,
                    ..
                } = fn_info
                {
                    let stub = self.generate_foreign_stub(
                        fn_name,
                        signature,
                        generics,
                        abi.as_deref(),
                        &type_compiler,
                    );
                    items.extend(stub);
                }
            }
        }

        if items.is_empty() {
            None
        } else {
            Some(items)
        }
    }

    /// Generate a stub function that throws "not implemented" error.
    fn generate_foreign_stub(
        &self,
        name: &str,
        signature: &crate::semantic::FunctionType<'id>,
        generics: &[crate::semantic::GenericParamDef<'id>],
        abi: Option<&str>,
        type_compiler: &TypeCompiler,
    ) -> Vec<ModuleItem> {
        let func_name = name.to_case(Case::Camel);
        let ident = Ident::new(func_name.clone().into(), DUMMY_SP, SyntaxContext::empty());

        // Generate type parameters
        let type_params = if generics.is_empty() {
            None
        } else {
            let params: Vec<TsTypeParam> = generics
                .iter()
                .map(|g| TsTypeParam {
                    span: DUMMY_SP,
                    name: Ident::new(g.name.clone().into(), DUMMY_SP, SyntaxContext::empty()),
                    is_in: false,
                    is_out: false,
                    is_const: false,
                    constraint: type_compiler.compile_trait_bounds(&g.bounds),
                    default: None,
                })
                .collect();
            Some(Box::new(TsTypeParamDecl {
                span: DUMMY_SP,
                params,
            }))
        };

        // Generate parameters with TypeScript type annotations
        let params: Vec<Param> = signature
            .param_names
            .iter()
            .zip(signature.param_types.iter())
            .map(|(param_name, param_type)| {
                let ts_name = if param_name.starts_with('_') {
                    param_name.clone()
                } else {
                    param_name.to_case(Case::Camel)
                };
                Param {
                    span: DUMMY_SP,
                    decorators: Vec::new(),
                    pat: Pat::Ident(swc_ecma_ast::BindingIdent {
                        id: Ident::new(ts_name.into(), DUMMY_SP, SyntaxContext::empty()),
                        type_ann: Some(Box::new(TsTypeAnn {
                            span: DUMMY_SP,
                            type_ann: Box::new(type_compiler.compile(param_type)),
                        })),
                    }),
                }
            })
            .collect();

        // Generate return type annotation
        let return_type = Some(Box::new(TsTypeAnn {
            span: DUMMY_SP,
            type_ann: Box::new(type_compiler.compile(&signature.return_type)),
        }));

        // Generate body: throw new Error("...")
        let error_msg = format!(
            "Foreign function '{}' from extern \"{}\" block is not implemented. FFI bridge required.",
            name,
            abi.unwrap_or("Rust")
        );

        let throw_stmt = Stmt::Throw(ThrowStmt {
            span: DUMMY_SP,
            arg: Box::new(Expr::New(NewExpr {
                span: DUMMY_SP,
                callee: Box::new(Expr::Ident(Ident::new(
                    "Error".into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                ))),
                args: Some(vec![ExprOrSpread {
                    spread: None,
                    expr: Box::new(Expr::Lit(swc_ecma_ast::Lit::Str(Str {
                        span: DUMMY_SP,
                        value: error_msg.into(),
                        raw: None,
                    }))),
                }]),
                type_args: None,
                ctxt: SyntaxContext::empty(),
            })),
        });

        let body = BlockStmt {
            span: DUMMY_SP,
            stmts: vec![throw_stmt],
            ctxt: SyntaxContext::empty(),
        };

        let function = Function {
            params,
            decorators: Vec::new(),
            span: DUMMY_SP,
            body: Some(body),
            is_generator: false,
            is_async: false,
            type_params,
            return_type,
            ctxt: SyntaxContext::empty(),
        };

        vec![ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(ExportDecl {
            span: DUMMY_SP,
            decl: Decl::Fn(FnDecl {
                ident,
                declare: false,
                function: Box::new(function),
            }),
        }))]
    }
}
