//! # Semantic Analyzer: Field Access Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Field` variants.

use crate::semantic::{
    ResolvedExpressionKind, ResolvedType, SemanticAnalyzer,
    SymbolInfo,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes a field access expression (e.g., `user.name` or `point.0`).
    ///
    /// This function handles the following logic:
    /// 1.  Recursively analyzes the base expression (the object being accessed).
    /// 2.  Resolves the type of the base expression.
    /// 3.  Handles two kinds of field access:
    ///     a. **Named Field**: For structs with named fields (`user.name`), it looks up
    ///        the field in the struct's definition in the symbol table to find its type.
    ///     b. **Tuple Index**: For tuple structs or tuples (`point.0`), it accesses the
    ///        element by its index to find its type.
    /// 4.  Constructs the `ResolvedExpressionKind::FieldAccess` IR node.
    pub(super) fn analyze_expr_field(
        &mut self,
        expr: &syn::ExprField,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // 1. Analyze the base expression.
        let base = self.analyze_expr(&expr.base);

        // Extract the field name from the syntax (always available)
        let syntactic_field_name = match &expr.member {
            syn::Member::Named(ident) => ident.to_string(),
            syn::Member::Unnamed(index) => index.index.to_string(),
        };

        // 2. Resolve the field and its type based on the base's type.
        let (field_name, resolved_type) = match &base.resolved_type {
            // Case 3a: Accessing a field on a named struct.
            ResolvedType::Named(named_type) => {
                let field_name = if let syn::Member::Named(ident) = &expr.member {
                    ident.to_string()
                } else {
                    eprintln!("Error: Expected a named field for a struct.");
                    return (
                        ResolvedExpressionKind::Literal(crate::semantic::ResolvedLiteral::Unit),
                        ResolvedType::Unknown,
                    );
                };

                // Look up the struct's definition to find the field's type.
                let field_type = self
                    .module
                    .symbol_table
                    .get(named_type.id)
                    .and_then(|info| match info {
                        SymbolInfo::Struct { fields, .. } => fields
                            .iter()
                            .find(|(name, _)| *name == field_name)
                            .map(|(_, ty)| ty.clone()),
                        _ => None,
                    })
                    .unwrap_or_else(|| {
                        eprintln!(
                            "Error: No field `{}` on type `{}`.",
                            field_name, named_type.name
                        );
                        ResolvedType::Unknown
                    });

                (field_name, field_type)
            }
            // Case 3b: Accessing an element of a tuple.
            ResolvedType::Tuple(element_types) => {
                let index = if let syn::Member::Unnamed(index) = &expr.member {
                    index.index as usize
                } else {
                    eprintln!("Error: Expected a numeric index for a tuple.");
                    return (
                        ResolvedExpressionKind::Literal(crate::semantic::ResolvedLiteral::Unit),
                        ResolvedType::Unknown,
                    );
                };

                let field_type = element_types.get(index).cloned().unwrap_or_else(|| {
                    eprintln!(
                        "Error: No field at index {} for tuple with {} elements.",
                        index,
                        element_types.len()
                    );
                    ResolvedType::Unknown
                });

                (index.to_string(), field_type)
            }
            // Fallback: Use the syntactic field name even when type is unknown
            _ => {
                // Still produce valid code by using the field name from syntax
                (syntactic_field_name, ResolvedType::Unknown)
            }
        };

        // 4. Construct the final IR node.
        let kind = ResolvedExpressionKind::FieldAccess {
            base: Box::new(base),
            field: field_name,
        };

        (kind, resolved_type)
    }
}
