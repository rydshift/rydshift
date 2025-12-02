//! # Semantic Analyzer: If Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::If` variants.

use crate::semantic::{
    PrimitiveType, ResolvedBlock, ResolvedExpression, ResolvedExpressionKind, ResolvedLiteral,
    ResolvedStatement, ResolvedType, SemanticAnalyzer,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes an `if` or `if-else` expression.
    ///
    /// This function handles the following logic:
    /// 1.  Analyzes the condition expression and validates that its type is `bool`.
    /// 2.  Analyzes the `then` block.
    /// 3.  Analyzes the optional `else` block.
    /// 4.  Determines the result type of the entire expression by calling `unify_branch_types`
    ///     to find the common type of both branches.
    /// 5.  Constructs the `ResolvedExpressionKind::If` IR node.
    pub(super) fn analyze_expr_if(
        &mut self,
        expr: &syn::ExprIf,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // Check if this is an if-let pattern (e.g., `if let Some(x) = value`)
        let (condition, if_let_binding) = if let syn::Expr::Let(let_expr) = &*expr.cond {
            // This is an if-let pattern
            // Analyze the scrutinee (the expression being matched)
            let scrutinee = self.analyze_expr(&let_expr.expr);

            // Analyze the pattern to extract bindings
            let pattern = self.analyze_pattern(&let_expr.pat);

            // Generate the condition: scrutinee !== undefined
            let condition = ResolvedExpression {
                kind: ResolvedExpressionKind::BinaryOp {
                    op: crate::semantic::ResolvedBinaryOp::Ne,
                    left: Box::new(scrutinee.clone()),
                    right: Box::new(ResolvedExpression {
                        kind: ResolvedExpressionKind::Literal(ResolvedLiteral::Unit),
                        resolved_type: ResolvedType::Unit,
                    }),
                },
                resolved_type: ResolvedType::Primitive(PrimitiveType::Bool),
            };

            // Store the binding info (scrutinee and pattern) for injecting into then_block
            (condition, Some((scrutinee, pattern)))
        } else {
            // Regular if expression
            let condition = self.analyze_expr(&expr.cond);

            // Type-check the condition. It must be a boolean.
            if condition.resolved_type != ResolvedType::Primitive(PrimitiveType::Bool)
                && condition.resolved_type != ResolvedType::Unknown
            {
                eprintln!(
                    "Error: Mismatched types. `if` condition must be a boolean, but found `{:?}`.",
                    condition.resolved_type
                );
            }

            (condition, None)
        };

        // 3. Analyze the `then` block.
        let mut then_block = self.analyze_block(&expr.then_branch);

        // If this is an if-let, inject the destructuring statement at the start of then_block
        if let Some((scrutinee, pattern)) = if_let_binding {
            let let_stmt = ResolvedStatement::Let {
                pattern,
                resolved_type: scrutinee.resolved_type.clone(),
                initializer: Some(Box::new(scrutinee)),
            };
            then_block.statements.insert(0, let_stmt);
        }

        let then_type = then_block
            .tail_expression
            .as_ref()
            .map_or(ResolvedType::Unit, |e| e.resolved_type.clone());

        // 4. Analyze the optional `else` block and determine the final expression type.
        let (else_block, resolved_type) = if let Some((_, else_expr)) = &expr.else_branch {
            let else_block_analysis = self.analyze_block_from_expr(else_expr);
            let else_type = else_block_analysis
                .tail_expression
                .as_ref()
                .map_or(ResolvedType::Unit, |e| e.resolved_type.clone());

            // Unify the types of the two branches to find the common result type.
            let common_type = self.unify_branch_types(&then_type, &else_type);
            (Some(else_block_analysis), common_type)
        } else {
            // If there's no `else` block, the expression's type is always `()`.
            if then_type != ResolvedType::Unit {
                eprintln!(
                    "Error: `if` expression with no `else` must return `()`, but `then` branch returns `{:?}`.",
                    then_type
                );
            }
            (None, ResolvedType::Unit)
        };

        let kind = ResolvedExpressionKind::If {
            condition: Box::new(condition),
            then_block,
            else_block,
        };

        (kind, resolved_type)
    }

    /// A helper to analyze an expression that is expected to be a block,
    /// which is the case for `else` branches.
    fn analyze_block_from_expr(&mut self, expr: &syn::Expr) -> ResolvedBlock<'id> {
        match expr {
            syn::Expr::Block(expr_block) => self.analyze_block(&expr_block.block),
            // An `else if` is just a nested `if` expression. We wrap it in a block.
            syn::Expr::If(if_expr) => {
                let (kind, resolved_type) = self.analyze_expr_if(if_expr);
                ResolvedBlock {
                    statements: vec![],
                    tail_expression: Some(Box::new(ResolvedExpression {
                        kind,
                        resolved_type,
                    })),
                }
            }
            _ => {
                eprintln!("Error: Expected a block or `if` expression for `else` branch.");
                ResolvedBlock {
                    statements: vec![],
                    tail_expression: None,
                }
            }
        }
    }

    /// Finds the common type between two branches of an `if` or `match` expression.
    /// This is a core part of type inference.
    fn unify_branch_types(
        &self,
        then_type: &ResolvedType<'id>,
        else_type: &ResolvedType<'id>,
    ) -> ResolvedType<'id> {
        // If the types are identical, that's the common type.
        if then_type == else_type {
            return then_type.clone();
        }
        // If one branch is the `Never` type (`!`), the expression's type is the other branch's type.
        // This handles cases like `if condition { 5 } else { return; }`.
        if *then_type == ResolvedType::Never {
            return else_type.clone();
        }
        if *else_type == ResolvedType::Never {
            return then_type.clone();
        }
        // If one type is unknown, propagate the uncertainty.
        if *then_type == ResolvedType::Unknown || *else_type == ResolvedType::Unknown {
            return ResolvedType::Unknown;
        }

        // The types are different and neither is the `Never` type. This is a type error.
        // A more advanced compiler might search for a common supertype (trait),
        // but for our purposes, this is a definitive mismatch.
        eprintln!(
            "Error: `if` and `else` have incompatible types. Then: `{:?}`, Else: `{:?}`.",
            then_type, else_type
        );

        // Return the `then` type as a fallback to allow analysis to continue.
        then_type.clone()
    }
}
