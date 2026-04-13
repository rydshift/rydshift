use super::JsCodegen;
use crate::codegen::Codegen;
use crate::semantic::ResolvedExpression;
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    ArrowExpr, BlockStmt, BlockStmtOrExpr, CallExpr, Callee, Expr, ParenExpr, Stmt,
};

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_for_expr(
        &self,
        pattern: &crate::semantic::ResolvedPattern,
        iterator: &ResolvedExpression,
        block: &crate::semantic::ResolvedBlock,
    ) -> Expr {
        let iter_expr = self.compile_expr(iterator);
        let stmts = self.compile_block_stmts(block);
        // Compile the pattern for the loop variable
        let loop_var_pat = self.compile_pattern(pattern);

        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                span: DUMMY_SP,
                expr: Box::new(Expr::Arrow(ArrowExpr {
                    span: DUMMY_SP,
                    params: vec![],
                    body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                        span: DUMMY_SP,
                        stmts: vec![Stmt::ForOf(swc_core::ecma::ast::ForOfStmt {
                            span: DUMMY_SP,
                            is_await: false,
                            left: swc_core::ecma::ast::ForHead::VarDecl(Box::new(
                                swc_core::ecma::ast::VarDecl {
                                    span: DUMMY_SP,
                                    kind: swc_core::ecma::ast::VarDeclKind::Const,
                                    declare: false,
                                    decls: vec![swc_core::ecma::ast::VarDeclarator {
                                        span: DUMMY_SP,
                                        name: loop_var_pat,
                                        init: None,
                                        definite: false,
                                    }],
                                    ctxt: SyntaxContext::empty(),
                                },
                            )),
                            right: Box::new(iter_expr),
                            body: Box::new(Stmt::Block(BlockStmt {
                                span: DUMMY_SP,
                                stmts,
                                ctxt: SyntaxContext::empty(),
                            })),
                        })],
                        ctxt: SyntaxContext::empty(),
                    })),
                    is_async: false,
                    is_generator: false,
                    type_params: None,
                    return_type: None,
                    ctxt: SyntaxContext::empty(),
                })),
            }))),
            args: vec![],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        })
    }
}
