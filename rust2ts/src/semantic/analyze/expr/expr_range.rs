use crate::semantic::{ResolvedExpressionKind, ResolvedType, SemanticAnalyzer};

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub fn analyze_expr_range(
        &mut self,
        expr: &syn::ExprRange,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        let start = expr.start.as_ref().map(|e| Box::new(self.analyze_expr(e)));
        let end = expr.end.as_ref().map(|e| Box::new(self.analyze_expr(e)));

        // Check if inclusive (..=) or exclusive (..)
        let inclusive = matches!(expr.limits, syn::RangeLimits::Closed(_));

        // Infer element type from start or end
        let element_type = start
            .as_ref()
            .map(|s| s.resolved_type.clone())
            .or_else(|| end.as_ref().map(|e| e.resolved_type.clone()))
            .unwrap_or(ResolvedType::Unknown);

        // Range type is an iterator over the element type
        // For simplicity, we'll treat it as a slice of the element type
        let range_type = ResolvedType::Slice(Box::new(element_type));

        (
            ResolvedExpressionKind::Range {
                start,
                end,
                inclusive,
            },
            range_type,
        )
    }
}
