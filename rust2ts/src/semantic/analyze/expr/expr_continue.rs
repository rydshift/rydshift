//! # Semantic Analyzer: Continue Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Continue` variants.

use crate::semantic::{ResolvedExpressionKind, ResolvedType, SemanticAnalyzer};
use syn;

// To enable context-aware analysis, the `SemanticAnalyzer` struct in `mod.rs`
// would be updated to include a stack for tracking loop labels.
//
// pub struct SemanticAnalyzer<'a, 'id> {
//     ...,
//     // This stack would hold the label of the loop currently being analyzed.
//     loop_label_stack: Vec<Option<String>>,
// }
//
// When analyzing a loop, its label (`Some(String)` or `None`) would be pushed
// onto this stack and popped when the analysis is complete.

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes a `continue` expression.
    ///
    /// This function handles the following logic:
    /// 1.  Checks the `loop_label_stack` to ensure the `continue` statement
    ///     is actually inside a loop.
    /// 2.  If a label is provided (e.g., `continue 'outer`), it validates that an
    ///     enclosing loop with that specific label exists in the context stack.
    /// 3.  Determines the result type of the expression itself. Since `continue`
    ///     diverges, its type is always the "never" type (`!`).
    /// 4.  Constructs the `ResolvedExpressionKind::Continue` IR node.
    pub(super) fn analyze_expr_continue(
        &mut self,
        expr: &syn::ExprContinue,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // 1. Check if we are inside any loop.
        if self.loop_label_stack.is_empty() {
            eprintln!("Error: `continue` statement outside of a loop.");
        }

        // 2. If a label is present, validate it.
        if let Some(label) = &expr.label {
            let label_name = label.ident.to_string();
            // Search the context stack for a matching label.
            let is_valid_label = self
                .loop_label_stack
                .iter()
                .any(|l| l.as_deref() == Some(&label_name));
            if !is_valid_label {
                eprintln!("Error: Use of undeclared label `{}`.", label_name);
            }
        }

        // 3. The type of a `continue` expression itself is always `!`.
        let resolved_type = ResolvedType::Never;

        // 4. Construct the final IR node.
        let kind = ResolvedExpressionKind::Continue;

        (kind, resolved_type)
    }
}
