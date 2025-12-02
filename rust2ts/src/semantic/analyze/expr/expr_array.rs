//! # Semantic Analyzer: Array Literal Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Array` variants.

use crate::semantic::{ResolvedExpression, ResolvedExpressionKind, ResolvedType, SemanticAnalyzer};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes an array literal expression (e.g., `[1, 2, 3]` or `[0; 10]`).
    ///
    /// This function handles both forms of array literals:
    /// 1.  **List of elements**: It analyzes each element, then unifies their types
    ///     to find a common element type for the array.
    /// 2.  **Repeat expression**: It analyzes the value to be repeated and the
    ///     constant length expression.
    ///
    /// # Returns
    /// An `ArrayLiteral` or `Repeat` expression kind and the corresponding `Array` type.
    pub(super) fn analyze_expr_array(
        &mut self,
        expr: &syn::ExprArray,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // This handles the `[elem1, elem2, ...]` form.
        let elements: Vec<ResolvedExpression<'id>> = expr
            .elems
            .iter()
            .map(|elem_expr| self.analyze_expr(elem_expr))
            .collect();

        // Unify the types of all elements to find the common type.
        let element_types: Vec<ResolvedType<'id>> =
            elements.iter().map(|e| e.resolved_type.clone()).collect();
        let common_element_type = self.unify_element_types(&element_types);

        let resolved_type = ResolvedType::Array {
            element_type: Box::new(common_element_type),
            length: elements.len(),
        };

        let kind = ResolvedExpressionKind::ArrayLiteral(elements);

        (kind, resolved_type)
    }

    /// Finds the common type among a list of element types.
    /// This is a critical part of type inference for array literals.
    fn unify_element_types(&self, types: &[ResolvedType<'id>]) -> ResolvedType<'id> {
        if types.is_empty() {
            // An empty array `[]` needs more context to infer its type.
            return ResolvedType::Unknown;
        }

        // Find the first "real" type in the list, ignoring `Never` types.
        let first_type = match types.iter().find(|t| **t != ResolvedType::Never) {
            Some(t) => t,
            // If all elements are `!`, the array type is `[!; N]`.
            None => return ResolvedType::Never,
        };

        // Check if all other "real" types are compatible with the first one.
        for other_type in types {
            if *other_type != ResolvedType::Never
                && *other_type != ResolvedType::Unknown
                && *other_type != *first_type
            {
                eprintln!(
                    "Error: Mismatched types in array literal. Expected `{:?}`, but found `{:?}`.",
                    first_type, other_type
                );
                // On mismatch, we can't determine a common type.
                return ResolvedType::Unknown;
            }
        }

        first_type.clone()
    }
}
