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
        self.analyze_expr_tuple_with_expected(expr, None)
    }

    /// Analyzes a tuple literal with optional expected type hint.
    /// This enables bidirectional type inference for tuple elements.
    pub(super) fn analyze_expr_tuple_with_expected(
        &mut self,
        expr: &syn::ExprTuple,
        expected: Option<&ResolvedType<'id>>,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // Extract expected element types from the tuple type if available
        let expected_element_types: Option<&[ResolvedType<'id>]> = match expected {
            Some(ResolvedType::Tuple(elems)) => Some(elems.as_slice()),
            _ => None,
        };

        // Analyze each element with its expected type if available
        let elements: Vec<ResolvedExpression<'id>> = expr
            .elems
            .iter()
            .enumerate()
            .map(|(i, elem_expr)| {
                let expected_elem = expected_element_types.and_then(|e| e.get(i));
                self.analyze_expr_with_expected(elem_expr, expected_elem)
            })
            .collect();

        // Collect the resolved types of the elements.
        let element_types: Vec<ResolvedType<'id>> =
            elements.iter().map(|e| e.resolved_type.clone()).collect();

        // The resolved type of the expression is a tuple of the element types.
        let resolved_type = ResolvedType::Tuple(element_types);

        // Construct the final IR node.
        let kind = ResolvedExpressionKind::TupleLiteral(elements);

        (kind, resolved_type)
    }
}
