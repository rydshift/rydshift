//! # Semantic Analyzer: Tuple Literal Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Tuple` variants.

use crate::semantic::{ResolvedExpression, ResolvedExpressionKind, ResolvedType, SemanticAnalyzer};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes a tuple literal expression (e.g., `(1, true, "hello")`).
    ///
    /// This function handles the following logic:
    /// 1.  Iterates through each element expression within the tuple.
    /// 2.  Recursively calls `analyze_expr` for each element to get its
    ///     `ResolvedExpression` and `ResolvedType`.
    /// 3.  Collects the resolved types of all elements into a `Vec<ResolvedType>`.
    /// 4.  Constructs the final `ResolvedType::Tuple` from the collected element types.
    /// 5.  Constructs the `ResolvedExpressionKind::TupleLiteral` IR node.
    pub(super) fn analyze_expr_tuple(
        &mut self,
        expr: &syn::ExprTuple,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // 1. & 2. Analyze each element expression.
        let elements: Vec<ResolvedExpression<'id>> = expr
            .elems
            .iter()
            .map(|elem_expr| self.analyze_expr(elem_expr))
            .collect();

        // 3. Collect the resolved types of the elements.
        let element_types: Vec<ResolvedType<'id>> =
            elements.iter().map(|e| e.resolved_type.clone()).collect();

        // 4. The resolved type of the expression is a tuple of the element types.
        let resolved_type = ResolvedType::Tuple(element_types);

        // 5. Construct the final IR node.
        let kind = ResolvedExpressionKind::TupleLiteral(elements);

        (kind, resolved_type)
    }
}
