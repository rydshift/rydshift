//! # Semantic Analyzer: While Loop Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::While` variants.

use crate::semantic::{
    PrimitiveType, ResolvedExpressionKind, ResolvedType, SemanticAnalyzer,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes a `while` loop expression, managing the break and label contexts.
    pub(super) fn analyze_expr_while(
        &mut self,
        expr: &syn::ExprWhile,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        let label = expr.label.as_ref().map(|l| l.name.ident.to_string());

        // Push context: `while` loops cannot break with a value.
        self.enter_loop(None, label.clone());

        let condition = self.analyze_expr(&expr.cond);
        if condition.resolved_type != ResolvedType::Primitive(PrimitiveType::Bool)
            && condition.resolved_type != ResolvedType::Unknown
        {
            self.emit_error(format!(
                "Mismatched types. `while` condition must be a boolean, but found `{:?}`.",
                condition.resolved_type
            ));
        }

        let block = self.analyze_block(&expr.body);

        // Pop context after analysis.
        self.leave_loop();

        let kind = ResolvedExpressionKind::While {
            condition: Box::new(condition),
            block,
            label,
        };

        // The type of a `while` loop is always `()`.
        (kind, ResolvedType::Unit)
    }
}
