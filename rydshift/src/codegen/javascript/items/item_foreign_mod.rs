//! Foreign module code generation - generates stub functions for extern blocks.
//!
//! Special handling for `extern "JavaScript"` blocks:
//! - Functions are compiled to direct JavaScript calls, not stubs
//! - Supports calling browser APIs (document, window, etc.) from Rust code

use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::registry::{SymbolId, SymbolInfo};
use convert_case::{Case, Casing};
use swc_core::common::{Span, SyntaxContext, DUMMY_SP};
use swc_core::ecma::ast::{
    BlockStmt, CallExpr, Callee, Decl, Expr, ExportDecl, ExprOrSpread, FnDecl, Function, Ident,
    IdentName, MemberExpr, MemberProp, ModuleDecl, ModuleItem, NewExpr, Param, Pat, ReturnStmt,
    Stmt, Str, ThrowStmt,
};

impl<'a> JsCodegen<'a> {
    /// Generate JavaScript for a foreign module (extern block).
    ///
    /// For `extern "JavaScript"` blocks, generates passthrough functions that
    /// directly call the JavaScript global function/method.
    ///
    /// For other ABIs, creates stub functions that throw "not implemented" errors,
    /// with full JSDoc documentation of the expected function signatures.
    pub(crate) fn generate_foreign_module(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        let symbol = self.module.symbol_table.get(id)?;

        let SymbolInfo::ForeignModule { abi, functions } = symbol
        else {
            return None;
        };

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

    /// Generate a JavaScript passthrough function for `extern "JavaScript"` blocks.
    ///
    /// Function names use a special convention:
    /// - `document_getElementById` -> `document.getElementById(...)`
    /// - `window_alert` -> `window.alert(...)`
    /// - `console_log` -> `console.log(...)`
    /// - `my_func` -> `my_func(...)` (global function)
    fn generate_js_passthrough(
        &self,
        name: &str,
        signature: &crate::registry::FunctionType,
        type_compiler: &TypeCompiler,
    ) -> Vec<ModuleItem> {
        let func_name = name.to_case(Case::Camel);
        let ident = Ident::new(func_name.clone().into(), DUMMY_SP, SyntaxContext::empty());

        // Build JSDoc comment
        let mut jsdoc_lines = vec!["@extern JavaScript passthrough function".to_string()];

        // Add @param lines
        for (param_name, param_type) in signature.param_names.iter().zip(&signature.param_types) {
            let ts_name = if param_name.starts_with('_') {
                param_name.clone()
            } else {
                param_name.to_case(Case::Camel)
            };
            let type_str = type_compiler.compile(param_type);
            jsdoc_lines.push(format!("@param {{{}}} {}", type_str, ts_name));
        }

        // Add @returns line
        let return_type_str = type_compiler.compile(&signature.return_type);
        jsdoc_lines.push(format!("@returns {{{}}}", return_type_str));

        // Generate parameters
        let params: Vec<Param> = signature
            .param_names
            .iter()
            .map(|param_name| {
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
                        type_ann: None,
                    }),
                }
            })
            .collect();

        // Parse the function name to determine the call target
        // Convention: object_method -> object.method, just_func -> just_func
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

        // Attach JSDoc
        let comment_pos = self.next_comment_pos();
        self.attach_jsdoc(comment_pos, jsdoc_lines);

        let function = Function {
            params,
            decorators: Vec::new(),
            span: Span::new(comment_pos, comment_pos),
            body: Some(body),
            is_generator: false,
            is_async: false,
            type_params: None,
            return_type: None,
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
    ///
    /// - `document_getElementById` -> `document.getElementById(...)`
    /// - `window_location_href` -> `window.location.href` (property access with no args)
    /// - `alert` -> `alert(...)`
    fn build_js_call_expr(&self, name: &str, param_names: &[String]) -> Expr {
        // Build argument list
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

        // Parse name: split by underscore to get object.method chain
        let parts: Vec<&str> = name.split('_').collect();

        let callee_expr = if parts.len() == 1 {
            // Simple global function
            Expr::Ident(Ident::new(
                parts[0].to_case(Case::Camel).into(),
                DUMMY_SP,
                SyntaxContext::empty(),
            ))
        } else {
            // Object.method chain: document_getElementById -> document.getElementById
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

        // Build JSDoc comment
        let mut jsdoc_lines = vec![format!(
            "@extern Foreign function from `extern \"{}\"` block",
            abi.unwrap_or("Rust")
        )];
        jsdoc_lines.push("@throws {Error} Not implemented - requires FFI bridge".to_string());

        // Add @template lines for generics
        for generic in generics {
            jsdoc_lines.push(format!("@template {}", generic.name));
        }

        // Add @param lines
        for (param_name, param_type) in signature.param_names.iter().zip(&signature.param_types) {
            let ts_name = if param_name.starts_with('_') {
                param_name.clone()
            } else {
                param_name.to_case(Case::Camel)
            };
            let type_str = type_compiler.compile(param_type);
            jsdoc_lines.push(format!("@param {{{}}} {}", type_str, ts_name));
        }

        // Add @returns line
        let return_type_str = type_compiler.compile(&signature.return_type);
        jsdoc_lines.push(format!("@returns {{{}}}", return_type_str));

        // Generate parameters
        let params: Vec<Param> = signature
            .param_names
            .iter()
            .map(|param_name| {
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
                        type_ann: None,
                    }),
                }
            })
            .collect();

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

        // Attach JSDoc
        let comment_pos = self.next_comment_pos();
        self.attach_jsdoc(comment_pos, jsdoc_lines);

        let function = Function {
            params,
            decorators: Vec::new(),
            span: Span::new(comment_pos, comment_pos),
            body: Some(body),
            is_generator: false,
            is_async: false,
            type_params: None,
            return_type: None,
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
