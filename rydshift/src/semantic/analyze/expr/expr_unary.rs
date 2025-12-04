//! # Semantic Analyzer: Unary Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Unary` variants.

use crate::semantic::{
    DereferenceSemantics, PrimitiveType, ResolvedExpressionKind, ResolvedType, ResolvedUnaryOp,
    SemanticAnalyzer, SymbolInfo,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes a unary expression (`-x`, `!y`, `*z`).
    ///
    /// This function handles the following logic:
    /// 1.  Recursively analyzes the operand expression.
    /// 2.  Maps the `syn::UnOp` to our internal `ResolvedUnaryOp`.
    /// 3.  Determines the result type by resolving the appropriate trait (`Neg`, `Not`, `Deref`).
    /// 4.  Constructs the final `ResolvedExpression` IR node.
    pub(super) fn analyze_expr_unary(
        &mut self,
        expr: &syn::ExprUnary,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        let operand = self.analyze_expr(&expr.expr);

        match expr.op {
            // Handle negation (`-`)
            syn::UnOp::Neg(_) => {
                let op = ResolvedUnaryOp::Neg;
                // The result type is the `Output` of the `Neg` trait for the operand's type.
                let resolved_type = self.resolve_trait_output_type(
                    &operand.resolved_type,
                    &operand.resolved_type,
                    "Neg",
                );
                let kind = ResolvedExpressionKind::UnaryOp {
                    op,
                    operand: Box::new(operand),
                };
                (kind, resolved_type)
            }
            // Handle logical NOT (`!`)
            syn::UnOp::Not(_) => {
                let op = ResolvedUnaryOp::Not;
                // Type check: `!` only works on booleans.
                if operand.resolved_type != ResolvedType::Primitive(PrimitiveType::Bool) {
                    self.emit_error(format!(
                        "Cannot apply logical NOT `!` to non-boolean type {:?}.",
                        operand.resolved_type
                    ));
                }
                // The result type is the `Output` of the `Not` trait, which is always bool.
                let resolved_type = self.resolve_trait_output_type(
                    &operand.resolved_type,
                    &operand.resolved_type,
                    "Not",
                );
                let kind = ResolvedExpressionKind::UnaryOp {
                    op,
                    operand: Box::new(operand),
                };
                (kind, resolved_type)
            }
            // Handle dereferencing (`*`)
            syn::UnOp::Deref(_) => {
                // Check for unsafe dereference operations
                // Note: Raw pointers (*const T, *mut T) are not currently supported in the type system,
                // but this check is here for future use and as a guard against unknown dereferences.
                if matches!(&operand.resolved_type, ResolvedType::Unknown) && !self.is_unsafe_context() {
                    // Dereferencing an unknown type outside unsafe context could be invalid
                    self.emit_warning("Dereferencing unknown type outside unsafe context");
                }

                // The result type is the inner type of a reference, Box, etc.
                let resolved_type = self
                    .get_dereferenced_type(&operand.resolved_type)
                    .unwrap_or_else(|| {
                        eprintln!(
                            "Error: Type `{:?}` cannot be dereferenced.",
                            operand.resolved_type
                        );
                        ResolvedType::Unknown
                    });

                // Determine the dereference semantics based on whether the type is Copy
                let semantics = if self.is_copy_type(&resolved_type) {
                    DereferenceSemantics::Copy
                } else {
                    DereferenceSemantics::Move
                };

                let kind = ResolvedExpressionKind::Dereference {
                    inner: Box::new(operand),
                    semantics,
                };
                (kind, resolved_type)
            }
            // Handle any other unary operators (future-proofing)
            _ => {
                self.emit_error("Unknown unary operator");
                (
                    ResolvedExpressionKind::Literal(crate::semantic::ResolvedLiteral::Unit),
                    ResolvedType::Unknown,
                )
            }
        }
    }

    /// Check if a type implements the Copy trait.
    ///
    /// This is used to determine dereference semantics: Copy types can be
    /// bitwise copied, while non-Copy types require move semantics.
    fn is_copy_type(&self, ty: &ResolvedType<'id>) -> bool {
        match ty {
            // Primitives are always Copy
            ResolvedType::Primitive(_) => true,
            // Check Named types via symbol table for Copy trait impl
            ResolvedType::Named(named) => {
                if let Some(info) = self.module().symbol_table.get(named.id) {
                    match info {
                        SymbolInfo::Struct {
                            implemented_traits, ..
                        }
                        | SymbolInfo::Enum {
                            implemented_traits, ..
                        }
                        | SymbolInfo::Union {
                            implemented_traits, ..
                        } => implemented_traits
                            .values()
                            .any(|impl_info| impl_info.trait_name == "Copy"),
                        _ => false,
                    }
                } else {
                    false // Unknown symbol, assume not Copy
                }
            }
            // References are Copy (the reference itself, not what it points to)
            ResolvedType::Reference(_) => true,
            // Unit is Copy
            ResolvedType::Unit => true,
            // Everything else: assume not Copy
            _ => false,
        }
    }
}
