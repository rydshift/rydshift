//! # Semantic Analyzer: Await Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Await` (the `.await` syntax).

use crate::registry::{ResolvedType, SemanticAnalyzer};
use crate::semantic::ResolvedExpressionKind;

impl<'a> SemanticAnalyzer<'a> {
    /// Analyzes an await expression (`future.await`).
    ///
    /// The `.await` operator awaits a `Future` and yields its output value.
    /// This is only valid inside an async function/block. We use `is_async_context()`
    /// to validate this constraint.
    pub(super) fn analyze_expr_await(
        &mut self,
        expr: &syn::ExprAwait,
    ) -> (ResolvedExpressionKind, ResolvedType) {
        // Validate that we're in an async context
        if !self.is_async_context() {
            // In a real compiler, this would emit a diagnostic error:
            // "await is only allowed inside async functions or blocks"
            self.emit_warning("`.await` used outside of async context - this is invalid in Rust");
            self.emit_note(
                "the expression will be treated as a direct value access in the generated code",
            );
        }

        // Analyze the inner expression (the future)
        let future_expr = self.analyze_expr(&expr.base);

        // Extract the Output type from Future<Output=T> or impl Future<Output=T>
        // For simplicity, we handle common patterns:
        // - Generic type with "Future" base and type parameter
        // - Named type that is a known async return type
        let result_type = self.unwrap_future_type(&future_expr.resolved_type);

        (
            ResolvedExpressionKind::Await(Box::new(future_expr)),
            result_type,
        )
    }

    /// Extract the Output type from a Future type.
    ///
    /// Handles:
    /// - `Future<Output=T>` -> T
    /// - `impl Future<Output=T>` -> T
    /// - Unknown futures -> Unknown
    fn unwrap_future_type(&self, ty: &ResolvedType) -> ResolvedType {
        match ty {
            // Handle Generic types like Future<Output=T>
            ResolvedType::Generic(generic) => {
                let base_name = generic.base.name.as_str();
                if base_name == "Future" || base_name.ends_with("Future") {
                    // Try to extract the Output type parameter
                    if let Some(crate::registry::GenericParam::Type(output_type)) =
                        generic.params.first()
                    {
                        return output_type.clone();
                    }
                }
                // If we can't extract, return the full type (might be a custom future)
                ty.clone()
            }
            // For other types, just return as-is (could be a custom future impl)
            _ => ty.clone(),
        }
    }
}
