//! Foreign module code generation - generates stub functions for extern blocks.

use super::JsCodegen;
use crate::codegen::javascript::types::TypeCompiler;
use crate::semantic::{SymbolId, SymbolInfo};
use convert_case::{Case, Casing};
use swc_common::{Span, SyntaxContext, DUMMY_SP};
use swc_ecma_ast::{
    BlockStmt, Decl, Expr, ExportDecl, ExprOrSpread, FnDecl, Function, Ident, ModuleDecl,
    ModuleItem, NewExpr, Param, Pat, Stmt, Str, ThrowStmt,
};

impl<'a, 'id> JsCodegen<'a, 'id> {
    /// Generate JavaScript for a foreign module (extern block).
    ///
    /// Creates stub functions that throw "not implemented" errors,
    /// with full JSDoc documentation of the expected function signatures.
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
                    pat: Pat::Ident(swc_ecma_ast::BindingIdent {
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
