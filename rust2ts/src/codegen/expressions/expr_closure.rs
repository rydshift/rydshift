use crate::semantic::ResolvedExpression;
use swc_common::{DUMMY_SP, SyntaxContext};
use swc_ecma_ast::{ArrowExpr, BlockStmtOrExpr, Expr, Pat};
use super::Codegen;

impl<'a, 'id> Codegen<'a, 'id> {
    pub(crate) fn compile_closure(
        &self,
        params: &[crate::semantic::ResolvedPattern<'id>],
        body: &ResolvedExpression<'id>,
    ) -> Expr {
        use crate::codegen::types::TypeCompiler;

        // Compile each parameter pattern into a Pat with type annotations
        let type_compiler = TypeCompiler::new();
        let compiled_params: Vec<Pat> = params
            .iter()
            .map(|p| self.compile_pattern_with_type(p, &type_compiler))
            .collect();

        Expr::Arrow(ArrowExpr {
            span: DUMMY_SP,
            params: compiled_params,
            body: Box::new(BlockStmtOrExpr::Expr(Box::new(self.compile_expr(body)))),
            is_async: false,
            is_generator: false,
            type_params: None,
            return_type: None,
            ctxt: SyntaxContext::empty(),
        })
    }
}