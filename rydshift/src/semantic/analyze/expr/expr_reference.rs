//! # Semantic Analyzer: Reference Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Reference` variants.

use crate::registry::{ReferenceType, ResolvedType, SemanticAnalyzer};
use crate::semantic::ResolvedExpressionKind;
use syn;

impl<'a> SemanticAnalyzer<'a> {
    /// Analyzes a reference expression (e.g., `&x` or `&mut y`).
    ///
    /// This function handles the following logic:
    /// 1.  Recursively analyzes the inner expression being referenced.
    /// 2.  Constructs a `ResolvedType::Reference` based on the inner expression's
    ///     resolved type and the mutability of the reference.
    /// 3.  Constructs the `ResolvedExpressionKind::Reference` IR node.
    pub(super) fn analyze_expr_reference(
        &mut self,
        expr: &syn::ExprReference,
    ) -> (ResolvedExpressionKind, ResolvedType) {
        // 1. Analyze the inner expression.
        let inner_expression = self.analyze_expr(&expr.expr);

        // 2. Determine the mutability and construct the reference type.
        let is_mutable = expr.mutability.is_some();
        let resolved_type = ResolvedType::Reference(ReferenceType {
            element_type: Box::new(inner_expression.resolved_type.clone()),
            is_mutable,
            // Lifetimes are erased for our target.
            lifetime: None,
        });

        // 3. Construct the final IR node.
        let kind = ResolvedExpressionKind::Reference {
            expression: Box::new(inner_expression),
            is_mutable,
        };

        (kind, resolved_type)
    }
}
