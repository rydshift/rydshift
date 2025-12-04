//! # Semantic Analyzer: Expression Analysis

// Include all the expression-specific analyzer modules
mod expr_array;
mod expr_assign;
mod expr_await;
mod expr_binary;
mod expr_block;
mod expr_break;
mod expr_call;
mod expr_cast;
mod expr_closure;
mod expr_continue;
mod expr_field;
mod expr_for;
mod expr_if;
mod expr_index;
mod expr_let;
mod expr_literal;
mod expr_loop;
mod expr_macro;
mod expr_match;
mod expr_path;
mod expr_range;
mod expr_reference;
mod expr_return;
mod expr_struct;
mod expr_try;
mod expr_tuple;
mod expr_unary;
mod expr_while;
mod helpers;

use crate::semantic::{
    ResolvedExpression, ResolvedExpressionKind, ResolvedLiteral,
    ResolvedType, SemanticAnalyzer,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Backward-compatible entry point - delegates with None expected type.
    pub(super) fn analyze_expr(&mut self, expr: &syn::Expr) -> ResolvedExpression<'id> {
        self.analyze_expr_with_expected(expr, None)
    }

    /// Analyzes an expression with an optional expected type hint.
    /// The expected type enables bidirectional type inference for:
    /// - Generic method return types (e.g., .into(), .collect())
    /// - Struct field expressions
    /// - Array/tuple element types
    /// - Function call arguments
    pub(crate) fn analyze_expr_with_expected(
        &mut self,
        expr: &syn::Expr,
        expected: Option<&ResolvedType<'id>>,
    ) -> ResolvedExpression<'id> {
        let (kind, resolved_type) = match expr {
            // Expressions that benefit from expected type hints
            syn::Expr::MethodCall(e) => self.analyze_expr_method_call_with_expected(e, expected),
            syn::Expr::Call(e) => self.analyze_expr_call_with_expected(e, expected),
            syn::Expr::Tuple(e) => self.analyze_expr_tuple_with_expected(e, expected),
            syn::Expr::Array(e) => self.analyze_expr_array_with_expected(e, expected),
            syn::Expr::Closure(e) => self.analyze_expr_closure_with_expected(e, expected),
            syn::Expr::Paren(e) => return self.analyze_expr_with_expected(&e.expr, expected),

            // Expressions that don't need expected type - use existing analysis
            syn::Expr::Path(e) => self.analyze_expr_path(e),
            syn::Expr::Lit(e) => self.analyze_expr_lit(&e.lit),
            syn::Expr::Block(e) => self.analyze_expr_block(e),
            syn::Expr::Match(e) => self.analyze_expr_match(e),
            syn::Expr::Binary(e) => self.analyze_expr_binary(e),
            syn::Expr::Unary(e) => self.analyze_expr_unary(e),
            syn::Expr::If(e) => self.analyze_expr_if(e),
            syn::Expr::Struct(e) => self.analyze_expr_struct(e),
            syn::Expr::Field(e) => self.analyze_expr_field(e),
            syn::Expr::Index(e) => self.analyze_expr_index(e),
            syn::Expr::Loop(e) => self.analyze_expr_loop(e),
            syn::Expr::While(e) => self.analyze_expr_while(e),
            syn::Expr::ForLoop(e) => self.analyze_expr_for(e),
            syn::Expr::Reference(e) => self.analyze_expr_reference(e),
            syn::Expr::Cast(e) => self.analyze_expr_cast(e),
            syn::Expr::Return(e) => self.analyze_expr_return(e),
            syn::Expr::Break(e) => self.analyze_expr_break(e),
            syn::Expr::Continue(e) => self.analyze_expr_continue(e),
            syn::Expr::Assign(e) => self.analyze_expr_assign(e),
            syn::Expr::Range(e) => self.analyze_expr_range(e),
            syn::Expr::Let(e) => self.analyze_expr_let(e),
            syn::Expr::Macro(e) => self.analyze_expr_macro(e),
            syn::Expr::Try(e) => self.analyze_expr_try(e),
            syn::Expr::Await(e) => self.analyze_expr_await(e),
            _ => (
                ResolvedExpressionKind::Literal(ResolvedLiteral::Unit),
                ResolvedType::Unit,
            ),
        };
        ResolvedExpression {
            kind,
            resolved_type,
        }
    }
}
