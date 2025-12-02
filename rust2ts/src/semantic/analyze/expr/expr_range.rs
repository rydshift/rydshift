use crate::semantic::{ResolvedExpressionKind, ResolvedLiteral, ResolvedType, SemanticAnalyzer};

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub fn analyze_expr_range(
        &mut self,
        expr: &syn::ExprRange,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // For now, treat ranges as Unknown type - they're typically used in iterators
        let _start = expr.start.as_ref().map(|e| self.analyze_expr(e));
        let _end = expr.end.as_ref().map(|e| self.analyze_expr(e));
        (
            ResolvedExpressionKind::Literal(ResolvedLiteral::Unit),
            ResolvedType::Unknown,
        )
    }
}
