//! # Semantic Analyzer: Index Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Index` variants.

use crate::semantic::{
    PrimitiveType, ResolvedExpressionKind, ResolvedType, SemanticAnalyzer,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes an index expression (e.g., `my_array[i]`).
    ///
    /// This function handles the following logic:
    /// 1.  Recursively analyzes the base expression (the collection being indexed).
    /// 2.  Recursively analyzes the index expression.
    /// 3.  Validates that the index expression's type is a number (`usize`).
    /// 4.  Determines the result type of the access. This is done by checking if the
    ///     base type is an array/slice or if it implements the `Index` trait, and then
    ///     finding the corresponding element type or `Output` associated type.
    /// 5.  Constructs the `ResolvedExpressionKind::IndexAccess` IR node.
    pub(super) fn analyze_expr_index(
        &mut self,
        expr: &syn::ExprIndex,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // 1. & 2. Analyze the base and index expressions.
        let base = self.analyze_expr(&expr.expr);
        let index = self.analyze_expr(&expr.index);

        // 3. Type-check the index. It must be a `usize` (which we map to BigInt).
        match &index.resolved_type {
            ResolvedType::Primitive(PrimitiveType::BigInt) | ResolvedType::Unknown => {
                // This is a valid index type.
            }
            _ => {
                eprintln!(
                    "Error: Index expression must be of type `usize`, but found `{:?}`.",
                    index.resolved_type
                );
            }
        }

        // 4. Determine the result type of the index operation.
        let resolved_type = match &base.resolved_type {
            // If the base is an array or slice, the result is the element type.
            ResolvedType::Array { element_type, .. } | ResolvedType::Slice(element_type) => {
                *element_type.clone()
            }
            // For other types, we need to resolve the `Index` trait.
            _ => {
                // The `resolve_trait_output_type` function can be used here as it
                // simulates looking up `impl Index for Type` and finding `type Output`.
                self.resolve_trait_output_type(&base.resolved_type, &index.resolved_type, "Index")
            }
        };

        // 5. Construct the final IR node.
        let kind = ResolvedExpressionKind::IndexAccess {
            base: Box::new(base),
            index: Box::new(index),
        };

        (kind, resolved_type)
    }
}
