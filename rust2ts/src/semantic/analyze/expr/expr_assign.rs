use crate::semantic::{ResolvedAssignOp, ResolvedExpressionKind, ResolvedType, SemanticAnalyzer};

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub fn analyze_expr_assign(
        &mut self,
        expr: &syn::ExprAssign,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        let target = self.analyze_expr(&expr.left);
        let value = self.analyze_expr(&expr.right);

        // Assignment is a statement-level expression returning unit
        (
            ResolvedExpressionKind::Assign {
                target: Box::new(target),
                op: ResolvedAssignOp::Assign,
                value: Box::new(value),
            },
            ResolvedType::Unit,
        )
    }
}
