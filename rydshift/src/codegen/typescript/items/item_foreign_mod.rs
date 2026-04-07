//! Foreign module code generation - generates stub functions for extern blocks.
//!
//! Special handling for `extern "JavaScript"` blocks:
//! - Functions are compiled to direct JavaScript calls, not stubs
//! - Supports calling browser APIs (document, window, etc.) from Rust code

use super::TsCodegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{SymbolId, SymbolInfo};
use convert_case::{Case, Casing};
use swc_core::common::{SyntaxContext, DUMMY_SP};
use swc_core::ecma::ast::{
    BlockStmt, CallExpr, Callee, Decl, Expr, ExportDecl, ExprOrSpread, FnDecl, Function, Ident,
    IdentName, MemberExpr, MemberProp, ModuleDecl, ModuleItem, NewExpr, Param, Pat, ReturnStmt,
    Stmt, Str, ThrowStmt, TsTypeAnn, TsTypeParam, TsTypeParamDecl,
};

impl<'a> TsCodegen<'a> {
    /// Generate TypeScript for a foreign module (extern block).
    ///
    /// For `extern "JavaScript"` blocks, generates passthrough functions that
    /// directly call the JavaScript global function/method.
    ///
    /// For other ABIs, creates stub functions that throw "not implemented" errors,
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

        let is_js_passthrough = abi.as_deref() == Some("JavaScript");
        let mut items = Vec::new();
        let type_compiler = TypeCompiler::new();

        for (fn_name, fn_id) in functions {
            if let Some(SymbolInfo::Function {
                signature,
                generics,
                ..
            }) = self.module.symbol_table.get(*fn_id)
            {
                let generated = if is_js_passthrough {
                    self.generate_js_passthrough(fn_name, signature, &type_compiler)
                } else {
                    self.generate_foreign_stub(
                        fn_name,
                        signature,
                        generics,
                        abi.as_deref(),
                        &type_compiler,
                    )
                };
                items.extend(generated);
            }
        }

        if items.is_empty() {
            None
        } else {
            Some(items)
        }
    }

    /// Generate a TypeScript passthrough function for `extern "JavaScript"` blocks.
    fn generate_js_passthrough(
        &self,
        name: &str,
        signature: &crate::registry::FunctionType,
        type_compiler: &TypeCompiler,
    ) -> Vec<ModuleItem> {
        let func_name = name.to_case(Case::Camel);
        let ident = Ident::new(func_name.clone().into(), DUMMY_SP, SyntaxContext::empty());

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
                    pat: Pat::Ident(swc_core::ecma::ast::BindingIdent {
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

        // Parse the function name to determine the call target
        let call_expr = self.build_js_call_expr(name, &signature.param_names);

        // Generate body: return jsCall(args)
        let body_stmt = if *signature.return_type == crate::registry::ResolvedType::Unit {
            Stmt::Expr(swc_core::ecma::ast::ExprStmt {
                span: DUMMY_SP,
                expr: Box::new(call_expr),
            })
        } else {
            Stmt::Return(ReturnStmt {
                span: DUMMY_SP,
                arg: Some(Box::new(call_expr)),
            })
        };

        let body = BlockStmt {
            span: DUMMY_SP,
            stmts: vec![body_stmt],
            ctxt: SyntaxContext::empty(),
        };

        let function = Function {
            params,
            decorators: Vec::new(),
            span: DUMMY_SP,
            body: Some(body),
            is_generator: false,
            is_async: false,
            type_params: None,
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

    /// Build the JavaScript call expression based on the function name convention.
    fn build_js_call_expr(&self, name: &str, param_names: &[String]) -> Expr {
        let args: Vec<ExprOrSpread> = param_names
            .iter()
            .map(|param_name| {
                let ts_name = if param_name.starts_with('_') {
                    param_name.clone()
                } else {
                    param_name.to_case(Case::Camel)
                };
                ExprOrSpread {
                    spread: None,
                    expr: Box::new(Expr::Ident(Ident::new(
                        ts_name.into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ))),
                }
            })
            .collect();

        let parts: Vec<&str> = name.split('_').collect();

        let callee_expr = if parts.len() == 1 {
            Expr::Ident(Ident::new(
                parts[0].to_case(Case::Camel).into(),
                DUMMY_SP,
                SyntaxContext::empty(),
            ))
        } else {
            let mut expr = Expr::Ident(Ident::new(
                parts[0].into(),
                DUMMY_SP,
                SyntaxContext::empty(),
            ));

            for part in &parts[1..] {
                expr = Expr::Member(MemberExpr {
                    span: DUMMY_SP,
                    obj: Box::new(expr),
                    prop: MemberProp::Ident(IdentName::new(
                        part.to_case(Case::Camel).into(),
                        DUMMY_SP,
                    )),
                });
            }
            expr
        };

        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(callee_expr)),
            args,
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }

    /// Generate a stub function that throws "not implemented" error.
    fn generate_foreign_stub(
        &self,
        name: &str,
        signature: &crate::registry::FunctionType,
        generics: &[crate::registry::GenericParamDef],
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
                    pat: Pat::Ident(swc_core::ecma::ast::BindingIdent {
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
                    expr: Box::new(Expr::Lit(swc_core::ecma::ast::Lit::Str(Str {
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
