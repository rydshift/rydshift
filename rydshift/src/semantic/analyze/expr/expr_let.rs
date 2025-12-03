use crate::semantic::{
    PrimitiveType, ResolvedExpression, ResolvedExpressionKind, ResolvedLiteral, ResolvedType,
    SemanticAnalyzer,
};

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub fn analyze_expr_let(
        &mut self,
        expr: &syn::ExprLet,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // `if let Some(x) = value` patterns
        // The expression being matched
        let scrutinee = self.analyze_expr(&expr.expr);

        // Analyze the pattern to extract bindings
        let _pattern = self.analyze_pattern(&expr.pat);

        // For `if let`, the result is a boolean (whether the pattern matches)
        // For Option types, this becomes `value !== null`
        // For now, we generate a comparison against null
        let kind = ResolvedExpressionKind::BinaryOp {
            op: crate::semantic::ResolvedBinaryOp::Ne,
            left: Box::new(scrutinee),
            right: Box::new(ResolvedExpression {
                kind: ResolvedExpressionKind::Literal(ResolvedLiteral::Unit),
                resolved_type: ResolvedType::Unit,
            }),
        };

        (kind, ResolvedType::Primitive(PrimitiveType::Bool))
    }
}
