//! # Semantic Analyzer: Loop Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Loop` variants.

use crate::semantic::{ResolvedExpressionKind, ResolvedType, SemanticAnalyzer};
use syn::{
    self,
    visit::{self, Visit},
};

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes an infinite `loop` expression, managing the break and label contexts.
    ///
    /// This function is now fully self-contained and responsible for:
    /// 1.  Inferring the loop's break type by scanning for `break` expressions.
    /// 2.  Pushing the loop's label and inferred break type onto the context stacks.
    /// 3.  Analyzing the loop's body.
    /// 4.  Popping from the context stacks after analysis is complete.
    pub(super) fn analyze_expr_loop(
        &mut self,
        expr: &syn::ExprLoop,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // 1. Infer the break type and get the label.
        let label = expr.label.as_ref().map(|l| l.name.ident.to_string());
        let inferred_break_type = self.infer_loop_break_type(&expr.body, label.as_deref());

        // 2. Push context before analyzing the body.
        self.loop_break_type_stack.push(inferred_break_type.clone());
        self.loop_label_stack.push(label.clone());

        // 3. Analyze the loop's body.
        let block = self.analyze_block(&expr.body);

        // 4. Pop context after analysis.
        self.loop_label_stack.pop();
        self.loop_break_type_stack.pop();

        // The type of the loop expression is the type of the value it breaks with.
        let resolved_type = inferred_break_type.unwrap_or(ResolvedType::Never);
        let kind = ResolvedExpressionKind::Loop { block, label };

        (kind, resolved_type)
    }

    /// Performs a pre-pass scan of a loop's body to find all `break` expressions
    /// that belong to this loop and unifies their types.
    fn infer_loop_break_type(
        &mut self,
        block: &syn::Block,
        loop_label: Option<&str>,
    ) -> Option<ResolvedType<'id>> {
        let mut visitor = BreakFinderVisitor {
            analyzer: self,
            break_types: Vec::new(),
            target_label: loop_label,
        };
        visitor.visit_block(block);

        let break_types = visitor.break_types;

        if break_types.is_empty() {
            return None;
        }

        // Unify the types of all found break expressions.
        self.unify_branch_types_for_vec(break_types)
    }
}

/// A dedicated AST visitor to find all `break` expressions that target a specific loop.
struct BreakFinderVisitor<'a, 'b, 'id> {
    analyzer: &'a mut SemanticAnalyzer<'b, 'id>,
    break_types: Vec<ResolvedType<'id>>,
    target_label: Option<&'a str>,
}

impl<'ast, 'a, 'b, 'id> Visit<'ast> for BreakFinderVisitor<'a, 'b, 'id> {
    fn visit_expr_break(&mut self, break_expr: &'ast syn::ExprBreak) {
        let break_label = break_expr.label.as_ref().map(|l| l.ident.to_string());
        if self.target_label == break_label.as_deref()
            && let Some(value_expr) = &break_expr.expr {
                let resolved_value = self.analyzer.analyze_expr(value_expr);
                self.break_types.push(resolved_value.resolved_type);
            }
    }

    // Stop the visitor from descending into nested loops.
    fn visit_expr_loop(&mut self, _i: &'ast syn::ExprLoop) {}
    fn visit_expr_while(&mut self, _i: &'ast syn::ExprWhile) {}
    fn visit_expr_for_loop(&mut self, _i: &'ast syn::ExprForLoop) {}

    fn visit_expr(&mut self, expr: &'ast syn::Expr) {
        visit::visit_expr(self, expr);
    }
}
