//! # Semantic Analyzer: Return Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Return` variants.

use crate::semantic::{ResolvedExpressionKind, ResolvedType, SemanticAnalyzer};
use syn;

// To enable context-aware analysis, the `SemanticAnalyzer` struct in `mod.rs`
// would be updated to include a stack for tracking the current function's context.
//
// pub struct SemanticAnalyzer<'a, 'id> {
//     ...,
//     // This stack would hold the return type of the function currently being analyzed.
//     function_return_type_stack: Vec<ResolvedType<'id>>,
// }
//
// When `analyze_item_fn` begins analyzing a function, it would push the function's
// return type onto this stack. When it finishes, it would pop it off.

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes a `return` expression.
    ///
    /// This function handles the following logic:
    /// 1.  Analyzes the optional expression being returned.
    /// 2.  Performs a type check to ensure the returned value's type matches the
    ///     enclosing function's declared return type by looking at the context stack.
    /// 3.  Determines the result type of the expression itself. Since `return`
    ///     diverges and never produces a value at its location, its type is
    ///     always the "never" type (`!`).
    /// 4.  Constructs the `ResolvedExpressionKind::Return` IR node.
    pub(super) fn analyze_expr_return(
        &mut self,
        expr: &syn::ExprReturn,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // 1. Analyze the inner expression, if it exists.
        let return_value = expr
            .expr
            .as_ref()
            .map(|return_expr| Box::new(self.analyze_expr(return_expr)));

        // 2. Look up the expected return type from the function context stack.
        if let Some(expected_return_type) = self.function_return_type_stack.last() {
            let actual_return_type = return_value
                .as_ref()
                .map_or(ResolvedType::Unit, |v| v.resolved_type.clone());

            // Perform the type check.
            if *expected_return_type != actual_return_type
                && actual_return_type != ResolvedType::Unknown
            {
                eprintln!(
                    "Error: Mismatched return type. Function expects `{:?}`, but found `{:?}`.",
                    expected_return_type, actual_return_type
                );
            }
        } else {
            // This case would indicate a `return` statement outside of a function,
            // which is a syntax error caught by `rustc` before our analyzer runs.
            eprintln!("Error: `return` statement outside of a function.");
        }

        // 3. The type of a `return` expression itself is always `!`.
        let resolved_type = ResolvedType::Never;

        // 4. Construct the final IR node.
        let kind = ResolvedExpressionKind::Return(return_value);

        (kind, resolved_type)
    }
}
