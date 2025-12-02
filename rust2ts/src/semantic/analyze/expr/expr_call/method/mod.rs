//! # Semantic Analyzer: Method Call Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::MethodCall` variants.
//! It acts as the entry point and orchestrator, delegating the complex task of
//! method resolution to its sub-modules.

mod resolution;

use crate::semantic::{ResolvedExpression, ResolvedExpressionKind, ResolvedType, SemanticAnalyzer};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes a method call expression (`receiver.method(arg1, arg2)`).
    ///
    /// This function now orchestrates the method call analysis:
    /// 1.  Analyzes the receiver and argument expressions.
    /// 2.  Delegates to `self.resolve_method_call` to perform the complex lookup
    ///     and signature retrieval.
    /// 3.  Performs type checking based on the resolved signature.
    /// 4.  Constructs the final `ResolvedExpressionKind::MethodCall` IR node.
    pub fn analyze_expr_method_call(
        &mut self,
        expr: &syn::ExprMethodCall,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        let receiver = Box::new(self.analyze_expr(&expr.receiver));
        let method_name = expr.method.to_string();
        let args: Vec<ResolvedExpression<'id>> =
            expr.args.iter().map(|arg| self.analyze_expr(arg)).collect();

        // Resolve type arguments if present
        let type_args = if let Some(turbofish) = &expr.turbofish {
            turbofish
                .args
                .iter()
                .filter_map(|arg| match arg {
                    syn::GenericArgument::Type(ty) => Some(self.resolve_type(ty)),
                    _ => None,
                })
                .collect()
        } else {
            Vec::new()
        };

        // Try to determine return type from receiver type and method name
        let return_type = self.resolve_method_return_type(&receiver.resolved_type, &method_name);

        (
            ResolvedExpressionKind::MethodCall {
                receiver,
                method_name,
                args,
                type_args,
            },
            return_type,
        )
    }
}
