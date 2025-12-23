use crate::codegen::Codegen;
use crate::semantic::ResolvedBlock;
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    ArrowExpr, BlockStmt, BlockStmtOrExpr, CallExpr, Callee, Expr, ParenExpr, ReturnStmt, Stmt,
};

use super::JsCodegen;

impl<'a> JsCodegen<'a> {
    /// Compile a block into an SWC BlockStmt
    pub(crate) fn compile_block(&self, block: &ResolvedBlock) -> BlockStmt {
        BlockStmt {
            span: DUMMY_SP,
            stmts: self.compile_block_stmts(block),
            ctxt: SyntaxContext::empty(),
        }
    }

    pub(crate) fn compile_block_value(&self, block: &ResolvedBlock) -> Expr {
        // If the block has statements, wrap in an IIFE to execute them
        if !block.statements.is_empty() {
            // Build IIFE: (() => { statements...; return tail; })()
            let mut stmts: Vec<Stmt> = block
                .statements
                .iter()
                .flat_map(|stmt| self.compile_stmt(stmt))
                .collect();

            // Add return statement for tail expression
            if let Some(tail) = &block.tail_expression {
                stmts.push(Stmt::Return(ReturnStmt {
                    span: DUMMY_SP,
                    arg: Some(Box::new(self.compile_expr(tail))),
                }));
            }

            // Wrap in IIFE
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
        } else if let Some(tail) = &block.tail_expression {
            self.compile_expr(tail)
        } else {
            self.undefined_expr()
        }
    }
}
