use super::JsCodegen;
use crate::codegen::Codegen;
use crate::semantic::ResolvedExpression;
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{ArrowExpr, BlockStmtOrExpr, Expr, ParenExpr, Pat};

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_closure(
        &self,
        params: &[crate::semantic::ResolvedPattern],
        body: &ResolvedExpression,
    ) -> Expr {
        use crate::codegen::javascript::types::TypeCompiler;

        // Compile each parameter pattern into a Pat with type annotations
        let type_compiler = TypeCompiler::with_shim_tracker(self.shim_tracker());
        let compiled_params: Vec<Pat> = params
            .iter()
            .map(|p| self.compile_pattern_with_type(p, &type_compiler))
            .collect();

        let body_expr = self.compile_expr(body);

        // Wrap object literals in parentheses to avoid ambiguity with block statements
        // e.g., (x) => ({ a: 1 }) instead of (x) => { a: 1 }
        let body_expr = if matches!(body_expr, Expr::Object(_)) {
            Expr::Paren(ParenExpr {
                span: DUMMY_SP,
                expr: Box::new(body_expr),
            })
        } else {
            body_expr
        };

        Expr::Arrow(ArrowExpr {
            span: DUMMY_SP,
            params: compiled_params,
            body: Box::new(BlockStmtOrExpr::Expr(Box::new(body_expr))),
            is_async: false,
            is_generator: false,
            type_params: None,
            return_type: None,
            ctxt: SyntaxContext::empty(),
        })
    }
}
