//! # Semantic Analyzer: Break Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Break` variants.

use crate::registry::{ResolvedType, SemanticAnalyzer};
use crate::semantic::ResolvedExpressionKind;
use syn;

impl<'a> SemanticAnalyzer<'a> {
    /// Analyzes a `break` expression.
    ///
    /// This function handles the following logic:
    /// 1.  Analyzes the optional expression being returned from the loop.
    /// 2.  Looks up the current loop's context from the `loop_break_type_stack`.
    /// 3.  Performs a type check to ensure the `break` value's type matches the
    ///     loop's expected break type (if any).
    /// 4.  Determines the result type of the expression itself. Since `break`
    ///     diverges, its type is always the "never" type (`!`).
    /// 5.  Constructs the `ResolvedExpressionKind::Break` IR node.
    pub(super) fn analyze_expr_break(
        &mut self,
        expr: &syn::ExprBreak,
    ) -> (ResolvedExpressionKind, ResolvedType) {
        // 1. Analyze the inner expression, if it exists.
        let break_value = expr
            .expr
            .as_ref()
            .map(|break_expr| Box::new(self.analyze_expr(break_expr)));

        // 2. Look up the expected break type from the loop context stack.
        let label = expr.label.as_ref().map(|l| l.ident.to_string());
        if let Some(expected_break_type) = self.find_loop_break_type(label.as_deref()) {
            let actual_break_type = break_value
                .as_ref()
                .map_or(ResolvedType::Unit, |v| v.resolved_type.clone());

            // 3. Perform the type check.
            match expected_break_type {
                // This is a `loop` that can break with a value.
                Some(expected_type) => {
                    // An `Unknown` type means we inferred the loop's break type from
                    // this or another break. A full implementation would unify all break types.
                    if *expected_type != actual_break_type
                        && *expected_type != ResolvedType::Unknown
                        && actual_break_type != ResolvedType::Unknown
                    {
                        self.emit_error(format!(
                            "Mismatched break type. Loop expects `{:?}`, but found `{:?}`.",
                            expected_type, actual_break_type
                        ));
                    }
                }
                // This is a `for` or `while` loop.
                None => {
                    if break_value.is_some() {
                        self.emit_error(
                            "`break` with a value is not allowed in this loop type (`for` or `while`)."
                        );
                    }
                }
            }
        } else {
            // This indicates a `break` outside of any loop.
            self.emit_error("`break` statement outside of a loop");
        }

        // 4. The type of a `break` expression itself is always `!`.
        let resolved_type = ResolvedType::Never;

        // 5. Construct the final IR node.
        let kind = ResolvedExpressionKind::Break(break_value);

        (kind, resolved_type)
    }
}
