//! # Semantic Analyzer: Try Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Try` (the `?` operator).

use crate::semantic::{ResolvedExpressionKind, ResolvedType, SemanticAnalyzer};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes a try expression (`expr?`).
    ///
    /// The `?` operator unwraps `Result` or `Option` values, propagating errors/None.
    /// In TypeScript, since we don't have an exact equivalent, we represent this
    /// as a special `Try` node in the IR. The code generator will be responsible
    /// for generating the appropriate control flow (e.g., checking for error and returning).
    pub(super) fn analyze_expr_try(
        &mut self,
        expr: &syn::ExprTry,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        let operand = self.analyze_expr(&expr.expr);

        // Determine the result type based on the operand's type.
        // If operand is Result<T, E>, the result is T.
        // If operand is Option<T>, the result is T.
        // Otherwise, fallback to Unknown.
        let result_type = match &operand.resolved_type {
            ResolvedType::Generic(generic) => {
                match generic.base.name.as_str() {
                    "Result" => {
                        // Result<T, E> -> T
                        if let Some(crate::semantic::GenericParam::Type(ok_type)) =
                            generic.params.first()
                        {
                            ok_type.clone()
                        } else {
                            ResolvedType::Unknown
                        }
                    }
                    "Option" => {
                        // Option<T> -> T
                        if let Some(crate::semantic::GenericParam::Type(some_type)) =
                            generic.params.first()
                        {
                            some_type.clone()
                        } else {
                            ResolvedType::Unknown
                        }
                    }
                    _ => ResolvedType::Unknown,
                }
            }
            _ => ResolvedType::Unknown,
        };

        (ResolvedExpressionKind::Try(Box::new(operand)), result_type)
    }
}
