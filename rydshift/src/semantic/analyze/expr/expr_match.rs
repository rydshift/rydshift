use crate::registry::{ResolvedType, SemanticAnalyzer};
use crate::semantic::ResolvedExpressionKind;

impl<'a> SemanticAnalyzer<'a> {
    pub(super) fn analyze_expr_match(
        &mut self,
        expr: &syn::ExprMatch,
    ) -> (ResolvedExpressionKind, ResolvedType) {
        let scrutinee = self.analyze_expr(&expr.expr);
        let scrutinee_type = scrutinee.resolved_type.clone();

        let mut arms = Vec::new();
        let mut result_type = ResolvedType::Unknown;

        for arm in &expr.arms {
            // Enter match arm scope to isolate pattern bindings
            self.enter_scope(crate::semantic::ScopeKind::Match);

            // Pass the scrutinee type so prelude variants like `Ok(n)`/`Some(x)`
            // bind their inner generic param (e.g. `n: i32` from `Result<i32,_>`).
            let pattern = self.analyze_pattern_with_type(&arm.pat, &scrutinee_type);
            let guard = arm
                .guard
                .as_ref()
                .map(|(_, g)| Box::new(self.analyze_expr(g)));
            let body = Box::new(self.analyze_expr(&arm.body));

            // Use the first arm's type as the result type
            if result_type == ResolvedType::Unknown {
                result_type = body.resolved_type.clone();
            }

            arms.push(crate::semantic::ResolvedMatchArm {
                pattern,
                guard,
                body,
            });

            self.leave_scope();
        }

        (
            ResolvedExpressionKind::Match {
                expression: Box::new(scrutinee),
                arms,
            },
            result_type,
        )
    }
}
