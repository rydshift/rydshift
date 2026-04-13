use super::TsCodegen;
use crate::codegen::Codegen;
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    ArrowExpr, BlockStmt, BlockStmtOrExpr, CallExpr, Callee, Expr, ParenExpr,
};

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_block_expr(&self, block: &crate::semantic::ResolvedBlock) -> Expr {
        // If block has only a tail expression, return it directly
        if block.statements.is_empty()
            && let Some(tail) = &block.tail_expression
        {
            return self.compile_expr(tail);
        }

        // Otherwise, create an IIFE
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
                        stmts,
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
