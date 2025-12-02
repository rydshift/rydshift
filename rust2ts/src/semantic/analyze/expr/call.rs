//! # Semantic Analyzer: Function Call Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Call` variants.

use crate::semantic::{
    ResolvedExpression, ResolvedExpressionKind, ResolvedType, SemanticAnalyzer,
    SymbolInfo,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes a function call expression (`my_func(a, b)`).
    ///
    /// This function performs several key steps:
    /// 1. Analyzes the callee expression (the part being called).
    /// 2. Resolves the callee to a function symbol in the symbol table.
    /// 3. Retrieves the function's signature (parameter types and return type).
    /// 4. Analyzes each argument expression provided in the call.
    /// 5. Performs a basic type check to ensure argument types match parameter types.
    /// 6. Resolves any generic type arguments (e.g., in `collect::<Vec<_>>`).
    /// 7. Constructs the `ResolvedExpressionKind::FunctionCall` IR node.
    pub(super) fn analyze_expr_call(
        &mut self,
        expr: &syn::ExprCall,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // 1. Analyze the function/callee part of the expression.
        let callee_expr = self.analyze_expr(&expr.func);

        // 2. Resolve the function's SymbolId and its type signature.
        let (function_id, function_type) = match &callee_expr.kind {
            ResolvedExpressionKind::Variable(id) => {
                if let Some(SymbolInfo::Function { signature, .. }) =
                    self.module.symbol_table.get(*id)
                {
                    (*id, signature.clone())
                } else {
                    eprintln!("Error: Called object is not a function.");
                    // Return a placeholder IR node on error.
                    return (
                        ResolvedExpressionKind::Literal(crate::semantic::ResolvedLiteral::Unit),
                        ResolvedType::Unknown,
                    );
                }
            }
            _ => {
                eprintln!(
                    "Error: Calling complex expressions (like closures) is not yet supported."
                );
                return (
                    ResolvedExpressionKind::Literal(crate::semantic::ResolvedLiteral::Unit),
                    ResolvedType::Unknown,
                );
            }
        };

        // 3. Analyze each argument passed to the function.
        let args: Vec<ResolvedExpression<'id>> =
            expr.args.iter().map(|arg| self.analyze_expr(arg)).collect();

        // 4. Perform basic type checking.
        if args.len() != function_type.param_types.len() {
            eprintln!(
                "Error: Mismatched argument count. Expected {}, found {}.",
                function_type.param_types.len(),
                args.len()
            );
        } else {
            for (i, (arg, param_ty)) in args.iter().zip(&function_type.param_types).enumerate() {
                // A full type system would have a `is_assignable_to` check.
                // For now, we do a simple equality check.
                if arg.resolved_type != *param_ty && arg.resolved_type != ResolvedType::Unknown {
                    eprintln!(
                        "Error: Mismatched type for argument {}. Expected {:?}, found {:?}.",
                        i + 1,
                        param_ty,
                        arg.resolved_type
                    );
                }
            }
        }

        // 5. Resolve generic type arguments if they exist (e.g., `my_func::<String>()`).
        let type_args = if let syn::Expr::Path(p) = &*expr.func {
            p.path
                .segments
                .last()
                .map_or(vec![], |segment| match &segment.arguments {
                    syn::PathArguments::AngleBracketed(angle_args) => angle_args
                        .args
                        .iter()
                        .filter_map(|arg| match arg {
                            syn::GenericArgument::Type(ty) => Some(self.resolve_type(ty)),
                            _ => None,
                        })
                        .collect(),
                    _ => vec![],
                })
        } else {
            vec![]
        };

        // 6. Construct the final IR node.
        let kind = ResolvedExpressionKind::FunctionCall {
            function_id,
            args,
            type_args,
        };

        // The resolved type of the expression is the function's return type.
        let return_type = *function_type.return_type;

        (kind, return_type)
    }
}
