use super::JsCodegen;
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    ArrowExpr, BlockStmt, BlockStmtOrExpr, CallExpr, Callee, Expr, Lit, ParenExpr, Stmt,
};

impl<'a, 'id> JsCodegen<'a, 'id> {
    pub(crate) fn compile_loop_expr(&self, block: &crate::semantic::ResolvedBlock<'id>) -> Expr {
        // while (true) { ... }
        let stmts = self.compile_block_stmts(block);
        Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                span: DUMMY_SP,
                expr: Box::new(Expr::Arrow(ArrowExpr {
                    span: DUMMY_SP,
                    params: vec![],
                    body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                        span: DUMMY_SP,
                        stmts: vec![Stmt::While(swc_core::ecma::ast::WhileStmt {
                            span: DUMMY_SP,
                            test: Box::new(Expr::Lit(Lit::Bool(swc_core::ecma::ast::Bool {
                                span: DUMMY_SP,
                                value: true,
                            }))),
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
