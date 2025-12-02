use crate::semantic::{ResolvedExpressionKind, ResolvedType, SemanticAnalyzer};

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(super) fn analyze_expr_block(
        &mut self,
        expr: &syn::ExprBlock,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        let block = self.analyze_block(&expr.block);
        let ty = block
            .tail_expression
            .as_ref()
            .map(|e| e.resolved_type.clone())
            .unwrap_or(ResolvedType::Unit);
        (ResolvedExpressionKind::Block(block), ty)
    }
}
