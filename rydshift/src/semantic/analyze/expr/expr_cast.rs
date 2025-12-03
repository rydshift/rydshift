//! # Semantic Analyzer: Cast Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Cast` variants.

use crate::semantic::{
    PrimitiveType, ResolvedExpressionKind, ResolvedType, SemanticAnalyzer,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes a type cast expression (e.g., `value as NewType`).
    ///
    /// This function handles the following logic:
    /// 1.  Recursively analyzes the inner expression being cast.
    /// 2.  Resolves the target type specified after the `as` keyword.
    /// 3.  Performs a validity check on the cast. Rust has complex rules for what
    ///     casts are allowed. This implementation checks for common, valid casts
    ///     (e.g., between numeric types) and flags obviously invalid ones.
    /// 4.  The resolved type of the expression is always the target type.
    /// 5.  Constructs the `ResolvedExpressionKind::Cast` IR node.
    pub(super) fn analyze_expr_cast(
        &mut self,
        expr: &syn::ExprCast,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // 1. Analyze the inner expression.
        let inner_expression = self.analyze_expr(&expr.expr);

        // 2. Resolve the target type.
        let target_type = self.resolve_type(&expr.ty);

        // 3. Perform cast validity checks.
        self.validate_cast(&inner_expression.resolved_type, &target_type);

        // 4. & 5. Construct the final IR node.
        let kind = ResolvedExpressionKind::Cast {
            expression: Box::new(inner_expression),
            target_type: target_type.clone(),
        };

        (kind, target_type)
    }

    /// Validates if a cast from a source type to a target type is legal,
    /// implementing Rust's core casting rules relevant to a TypeScript target.
    fn validate_cast(&self, source_type: &ResolvedType<'id>, target_type: &ResolvedType<'id>) {
        let is_source_numeric = matches!(
            source_type,
            ResolvedType::Primitive(PrimitiveType::Number | PrimitiveType::BigInt)
        );
        let is_target_numeric = matches!(
            target_type,
            ResolvedType::Primitive(PrimitiveType::Number | PrimitiveType::BigInt)
        );

        // Rule: Allow casts between any two numeric types.
        if is_source_numeric && is_target_numeric {
            return;
        }

        // Rule: Allow casts from a boolean to a numeric type (`true` as u8 == 1).
        if *source_type == ResolvedType::Primitive(PrimitiveType::Bool) && is_target_numeric {
            return;
        }

        // Rule: Allow casts from a char to a numeric type (`'a' as u8 == 97`).
        if *source_type == ResolvedType::Primitive(PrimitiveType::Char) && is_target_numeric {
            return;
        }

        // Rule: Allow casts from `u8` to `char`.
        if *source_type == ResolvedType::Primitive(PrimitiveType::Number)
            && *target_type == ResolvedType::Primitive(PrimitiveType::Char)
        {
            // A full implementation would check if the source is specifically u8.
            return;
        }

        // Rule: Pointer casts are not applicable to the TypeScript target and are disallowed.
        if let ResolvedType::Reference(_) = source_type
            && let ResolvedType::Reference(_) = target_type {
                eprintln!(
                    "Error: Casting between reference types is not a valid `as` cast: {:?} to {:?}.",
                    source_type, target_type
                );
                return;
            }

        // If none of the above rules match, the cast is invalid.
        eprintln!(
            "Error: Invalid cast from `{:?}` to `{:?}`.",
            source_type, target_type
        );
    }
}
