//! # Semantic Analyzer: Binary Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Binary` variants.

use crate::semantic::{
    PrimitiveType, ResolvedAssignOp, ResolvedBinaryOp, ResolvedExpression,
    ResolvedExpressionKind, ResolvedType, SemanticAnalyzer, SymbolInfo,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes a binary expression (`a + b`, `x == y`, etc.).
    ///
    /// This function handles the following logic:
    /// 1.  Recursively analyzes the left-hand side (LHS) and right-hand side (RHS) expressions.
    /// 2.  Maps the `syn::BinOp` to our internal `ResolvedBinaryOp`.
    /// 3.  Determines the result type of the operation by resolving the appropriate
    ///     operator trait (`Add`, `PartialEq`, etc.) for the given types.
    /// 4.  Constructs the `ResolvedExpressionKind::BinaryOp` IR node.
    pub(super) fn analyze_expr_binary(
        &mut self,
        expr: &syn::ExprBinary,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        let left = self.analyze_expr(&expr.left);
        let right = self.analyze_expr(&expr.right);

        // Map the syn operator to our IR's operator enum.
        let op = match expr.op {
            syn::BinOp::Add(_) => ResolvedBinaryOp::Add,
            syn::BinOp::Sub(_) => ResolvedBinaryOp::Sub,
            syn::BinOp::Mul(_) => ResolvedBinaryOp::Mul,
            syn::BinOp::Div(_) => ResolvedBinaryOp::Div,
            syn::BinOp::Rem(_) => ResolvedBinaryOp::Rem,
            syn::BinOp::And(_) => ResolvedBinaryOp::And,
            syn::BinOp::Or(_) => ResolvedBinaryOp::Or,
            syn::BinOp::BitXor(_) => ResolvedBinaryOp::BitXor,
            syn::BinOp::BitAnd(_) => ResolvedBinaryOp::BitAnd,
            syn::BinOp::BitOr(_) => ResolvedBinaryOp::BitOr,
            syn::BinOp::Shl(_) => ResolvedBinaryOp::Shl,
            syn::BinOp::Shr(_) => ResolvedBinaryOp::Shr,
            syn::BinOp::Eq(_) => ResolvedBinaryOp::Eq,
            syn::BinOp::Lt(_) => ResolvedBinaryOp::Lt,
            syn::BinOp::Le(_) => ResolvedBinaryOp::Le,
            syn::BinOp::Ne(_) => ResolvedBinaryOp::Ne,
            syn::BinOp::Ge(_) => ResolvedBinaryOp::Ge,
            syn::BinOp::Gt(_) => ResolvedBinaryOp::Gt,
            // Assignment operators
            syn::BinOp::AddAssign(_) => {
                return self.make_assign_expr(left, right, ResolvedAssignOp::AddAssign);
            }
            syn::BinOp::SubAssign(_) => {
                return self.make_assign_expr(left, right, ResolvedAssignOp::SubAssign);
            }
            syn::BinOp::MulAssign(_) => {
                return self.make_assign_expr(left, right, ResolvedAssignOp::MulAssign);
            }
            syn::BinOp::DivAssign(_) => {
                return self.make_assign_expr(left, right, ResolvedAssignOp::DivAssign);
            }
            syn::BinOp::RemAssign(_) => {
                return self.make_assign_expr(left, right, ResolvedAssignOp::RemAssign);
            }
            syn::BinOp::BitAndAssign(_) => {
                return self.make_assign_expr(left, right, ResolvedAssignOp::BitAndAssign);
            }
            syn::BinOp::BitOrAssign(_) => {
                return self.make_assign_expr(left, right, ResolvedAssignOp::BitOrAssign);
            }
            syn::BinOp::BitXorAssign(_) => {
                return self.make_assign_expr(left, right, ResolvedAssignOp::BitXorAssign);
            }
            syn::BinOp::ShlAssign(_) => {
                return self.make_assign_expr(left, right, ResolvedAssignOp::ShlAssign);
            }
            syn::BinOp::ShrAssign(_) => {
                return self.make_assign_expr(left, right, ResolvedAssignOp::ShrAssign);
            }
            _ => {
                self.emit_error("Unsupported binary operator found");
                return (
                    ResolvedExpressionKind::Literal(crate::semantic::ResolvedLiteral::Unit),
                    ResolvedType::Unknown,
                );
            }
        };

        // Determine the result type of the operation.
        let resolved_type =
            self.resolve_binary_op_type(&op, &left.resolved_type, &right.resolved_type);

        let kind = ResolvedExpressionKind::BinaryOp {
            op,
            left: Box::new(left),
            right: Box::new(right),
        };

        (kind, resolved_type)
    }

    /// Resolves the resulting type of a binary operation by simulating trait resolution.
    fn resolve_binary_op_type(
        &self,
        op: &ResolvedBinaryOp,
        lhs_type: &ResolvedType<'id>,
        rhs_type: &ResolvedType<'id>,
    ) -> ResolvedType<'id> {
        match op {
            // Comparison operators check for `PartialEq` or `PartialOrd` and always result in `bool`.
            ResolvedBinaryOp::Eq | ResolvedBinaryOp::Ne => {
                if !self.types_implement_trait(lhs_type, rhs_type, "PartialEq") {
                    eprintln!(
                        "Error: Type `{:?}` does not implement `PartialEq` for `{:?}`.",
                        lhs_type, rhs_type
                    );
                }
                ResolvedType::Primitive(PrimitiveType::Bool)
            }
            ResolvedBinaryOp::Lt
            | ResolvedBinaryOp::Le
            | ResolvedBinaryOp::Gt
            | ResolvedBinaryOp::Ge => {
                if !self.types_implement_trait(lhs_type, rhs_type, "PartialOrd") {
                    eprintln!(
                        "Error: Type `{:?}` does not implement `PartialOrd` for `{:?}`.",
                        lhs_type, rhs_type
                    );
                }
                ResolvedType::Primitive(PrimitiveType::Bool)
            }

            // Logical operators require boolean operands and result in a boolean.
            ResolvedBinaryOp::And | ResolvedBinaryOp::Or => {
                if *lhs_type != ResolvedType::Primitive(PrimitiveType::Bool)
                    || *rhs_type != ResolvedType::Primitive(PrimitiveType::Bool)
                {
                    eprintln!(
                        "Error: Logical operators `&&` and `||` can only be used with booleans."
                    );
                }
                ResolvedType::Primitive(PrimitiveType::Bool)
            }

            // Arithmetic and bitwise operators resolve to their trait's `Output` type.
            ResolvedBinaryOp::Add => self.resolve_trait_output_type(lhs_type, rhs_type, "Add"),
            ResolvedBinaryOp::Sub => self.resolve_trait_output_type(lhs_type, rhs_type, "Sub"),
            ResolvedBinaryOp::Mul => self.resolve_trait_output_type(lhs_type, rhs_type, "Mul"),
            ResolvedBinaryOp::Div => self.resolve_trait_output_type(lhs_type, rhs_type, "Div"),
            ResolvedBinaryOp::Rem => self.resolve_trait_output_type(lhs_type, rhs_type, "Rem"),
            ResolvedBinaryOp::BitXor => {
                self.resolve_trait_output_type(lhs_type, rhs_type, "BitXor")
            }
            ResolvedBinaryOp::BitAnd => {
                self.resolve_trait_output_type(lhs_type, rhs_type, "BitAnd")
            }
            ResolvedBinaryOp::BitOr => self.resolve_trait_output_type(lhs_type, rhs_type, "BitOr"),
            ResolvedBinaryOp::Shl => self.resolve_trait_output_type(lhs_type, rhs_type, "Shl"),
            ResolvedBinaryOp::Shr => self.resolve_trait_output_type(lhs_type, rhs_type, "Shr"),
        }
    }

    /// Checks if a type implements a specific trait for another type by querying the symbol table.
    fn types_implement_trait(
        &self,
        lhs_type: &ResolvedType<'id>,
        rhs_type: &ResolvedType<'id>,
        trait_name: &str,
    ) -> bool {
        // Primitives implement standard traits for themselves.
        if let ResolvedType::Primitive(_) = lhs_type
            && lhs_type == rhs_type {
                return true;
            }

        // For named types, we query the symbol table for `impl` blocks.
        if let ResolvedType::Named(named_type) = lhs_type
            && let Some(symbol_info) = self.module().symbol_table.get(named_type.id) {
                let implemented_traits = match symbol_info {
                    SymbolInfo::Struct {
                        implemented_traits, ..
                    } => Some(implemented_traits),
                    SymbolInfo::Enum {
                        implemented_traits, ..
                    } => Some(implemented_traits),
                    SymbolInfo::Union {
                        implemented_traits, ..
                    } => Some(implemented_traits),
                    _ => None,
                };

                if let Some(traits) = implemented_traits {
                    // Find the implementation of the trait we're looking for.
                    for impl_info in traits.values() {
                        if impl_info.trait_name == trait_name {
                            // Found an implementation of the trait. Now, check if the
                            // generic parameter for the RHS of the operation matches.
                            // For operator traits, this is typically the first generic parameter.
                            if let Some(expected_rhs_type) = impl_info.generic_bindings.get("Rhs") {
                                if *expected_rhs_type == *rhs_type {
                                    return true; // The types match, so the trait is implemented.
                                }
                            } else {
                                // If the trait has no generic parameter (like `Clone`),
                                // just finding the impl is enough.
                                return true;
                            }
                        }
                    }
                }
            }

        // If no implementation is found, return false.
        false
    }

    /// Resolves the `Output` associated type for an operator trait.
    /// This function queries the symbol table for the relevant `impl Trait for Type`
    /// block and extracts the associated `Output` type.
    pub(crate) fn resolve_trait_output_type(
        &self,
        lhs_type: &ResolvedType<'id>,
        rhs_type: &ResolvedType<'id>,
        trait_name: &str,
    ) -> ResolvedType<'id> {
        // Handle primitive types first, as their operator behavior is built-in.
        if let ResolvedType::Primitive(_) = lhs_type
            && *lhs_type == *rhs_type {
                return lhs_type.clone();
            }

        // For named types, we need to look up their trait implementations.
        if let ResolvedType::Named(named_type) = lhs_type
            && let Some(symbol_info) = self.module().symbol_table.get(named_type.id) {
                let implemented_traits = match symbol_info {
                    SymbolInfo::Struct {
                        implemented_traits, ..
                    } => Some(implemented_traits),
                    SymbolInfo::Enum {
                        implemented_traits, ..
                    } => Some(implemented_traits),
                    SymbolInfo::Union {
                        implemented_traits, ..
                    } => Some(implemented_traits),
                    _ => None,
                };

                if let Some(traits) = implemented_traits {
                    for impl_info in traits.values() {
                        if impl_info.trait_name == trait_name
                            && let Some(output_type) = impl_info.associated_types.get("Output") {
                                return output_type.clone();
                            }
                    }
                }
            }

        eprintln!(
            "Warning: Could not resolve trait `{}` for type `{:?}`. Defaulting to LHS type.",
            trait_name, lhs_type
        );
        lhs_type.clone()
    }

    /// Helper to create an assignment expression
    fn make_assign_expr(
        &self,
        target: ResolvedExpression<'id>,
        value: ResolvedExpression<'id>,
        op: ResolvedAssignOp,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // Assignment expressions have unit type
        let kind = ResolvedExpressionKind::Assign {
            target: Box::new(target),
            op,
            value: Box::new(value),
        };
        (kind, ResolvedType::Unit)
    }
}
