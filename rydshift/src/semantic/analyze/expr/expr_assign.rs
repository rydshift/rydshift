use crate::registry::{ResolvedType, SemanticAnalyzer};
use crate::semantic::{ResolvedAssignOp, ResolvedExpressionKind};

impl<'a> SemanticAnalyzer<'a> {
    pub fn analyze_expr_assign(
        &mut self,
        expr: &syn::ExprAssign,
    ) -> (ResolvedExpressionKind, ResolvedType) {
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
