//! # Semantic Analyzer: Array Literal Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Array` variants.

use crate::semantic::{PrimitiveType, ResolvedExpression, ResolvedExpressionKind, ResolvedType, SemanticAnalyzer};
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
        self.analyze_expr_array_with_expected(expr, None)
    }

    /// Analyzes an array literal with optional expected type hint.
    /// This enables bidirectional type inference for array elements.
    pub(super) fn analyze_expr_array_with_expected(
        &mut self,
        expr: &syn::ExprArray,
        expected: Option<&ResolvedType<'id>>,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // Extract expected element type from array/slice type if available
        let expected_element_type: Option<&ResolvedType<'id>> = match expected {
            Some(ResolvedType::Array { element_type, .. }) => Some(element_type.as_ref()),
            Some(ResolvedType::Slice(element_type)) => Some(element_type.as_ref()),
            _ => None,
        };

        // Analyze each element with the expected element type
        let mut elements: Vec<ResolvedExpression<'id>> = expr
            .elems
            .iter()
            .map(|elem_expr| self.analyze_expr_with_expected(elem_expr, expected_element_type))
            .collect();

        // Unify the types of all elements to find the common type.
        // If we have an expected element type, prefer that for unification.
        let element_types: Vec<ResolvedType<'id>> =
            elements.iter().map(|e| e.resolved_type.clone()).collect();
        let common_element_type = if let Some(expected_elem) = expected_element_type {
            // Use expected type as the unified type
            expected_elem.clone()
        } else {
            self.unify_element_types(&element_types)
        };

        // Coerce each element's type to the unified common type.
        // This ensures codegen has correct type info (e.g., Number → BigInt).
        for elem in &mut elements {
            self.coerce_to_type(elem, &common_element_type);
        }

        let resolved_type = ResolvedType::Array {
            element_type: Box::new(common_element_type),
            length: elements.len(),
        };

        let kind = ResolvedExpressionKind::ArrayLiteral(elements);

        (kind, resolved_type)
    }

    /// Finds the common type among a list of element types.
    /// This is a critical part of type inference for array literals.
    ///
    /// For numeric types, if any element is explicitly BigInt (e.g., from `1i64`),
    /// all Number types are coerced to BigInt.
    fn unify_element_types(&self, types: &[ResolvedType<'id>]) -> ResolvedType<'id> {
        if types.is_empty() {
            return ResolvedType::Unknown;
        }

        // Find the first "real" type (ignoring Never and Unknown)
        let first_real_type = types.iter()
            .find(|t| !matches!(t, ResolvedType::Never | ResolvedType::Unknown));

        let Some(first_type) = first_real_type else {
            // All types are Never or Unknown
            return if types.iter().all(|t| *t == ResolvedType::Never) {
                ResolvedType::Never
            } else {
                ResolvedType::Unknown
            };
        };

        // Try to unify all types with the first one
        let mut unified = first_type.clone();
        for other_type in types {
            if let Some(merged) = self.try_unify_types(&unified, other_type) {
                unified = merged;
            } else {
                // Types are incompatible
                return ResolvedType::Unknown;
            }
        }

        unified
    }

    /// Try to unify two types into a common type.
    /// Returns None if the types are incompatible.
    fn try_unify_types(&self, a: &ResolvedType<'id>, b: &ResolvedType<'id>) -> Option<ResolvedType<'id>> {
        // Equal types unify trivially
        if a == b {
            return Some(a.clone());
        }

        // Never and Unknown are wildcards
        match (a, b) {
            (ResolvedType::Never, other) | (other, ResolvedType::Never) => {
                return Some(other.clone());
            }
            (ResolvedType::Unknown, other) | (other, ResolvedType::Unknown) => {
                return Some(other.clone());
            }
            _ => {}
        }

        // Numeric coercion: Number and BigInt unify to BigInt
        // (In Rust, explicit i64 type propagates to untyped integer literals)
        match (a, b) {
            (ResolvedType::Primitive(PrimitiveType::Number), ResolvedType::Primitive(PrimitiveType::BigInt))
            | (ResolvedType::Primitive(PrimitiveType::BigInt), ResolvedType::Primitive(PrimitiveType::Number)) => {
                return Some(ResolvedType::Primitive(PrimitiveType::BigInt));
            }
            _ => {}
        }

        // Tuple types: unify element-by-element
        if let (ResolvedType::Tuple(a_elems), ResolvedType::Tuple(b_elems)) = (a, b) {
            if a_elems.len() != b_elems.len() {
                return None;
            }
            let unified_elems: Option<Vec<_>> = a_elems.iter()
                .zip(b_elems.iter())
                .map(|(ae, be)| self.try_unify_types(ae, be))
                .collect();
            return unified_elems.map(ResolvedType::Tuple);
        }

        // Types don't unify
        None
    }
}
