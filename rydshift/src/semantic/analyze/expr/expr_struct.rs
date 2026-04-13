//! # Semantic Analyzer: Struct Literal Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Struct` variants.

use crate::registry::{
    EnumVariant, NamedType, ResolvedType, SemanticAnalyzer, SymbolId, SymbolInfo,
};
use crate::semantic::{EnumVariantKind, ResolvedExpression, ResolvedExpressionKind};
use std::collections::HashSet;
use syn;

impl<'a> SemanticAnalyzer<'a> {
    /// Analyzes a struct literal expression (e.g., `User { id: 1, name: "A" }`).
    ///
    /// This function handles the following logic:
    /// 1.  Resolves the struct path (e.g., `User`) to a `SymbolId`.
    /// 2.  Looks up the struct's definition in the symbol table to get its fields.
    /// 3.  Analyzes each field expression provided in the literal.
    /// 4.  Performs type checking for each field against the struct's definition.
    /// 5.  Analyzes the optional `..base` expression for struct updates.
    /// 6.  Validates that all required fields are present and no extraneous fields exist.
    /// 7.  Constructs the `ResolvedExpressionKind::StructLiteral` IR node.
    ///
    /// Also handles enum struct variants (e.g., `Message::Move { x: 0, y: 0 }`).
    pub(super) fn analyze_expr_struct(
        &mut self,
        expr: &syn::ExprStruct,
    ) -> (ResolvedExpressionKind, ResolvedType) {
        // 1. Try to resolve the path - could be a simple struct name or an enum variant path
        let struct_name = if let Some(ident) = expr.path.get_ident() {
            ident.to_string()
        } else if expr.path.segments.len() == 2 {
            // This might be an enum struct variant like `Message::Move { x, y }`
            let enum_name = expr.path.segments[0].ident.to_string();
            let variant_name = expr.path.segments[1].ident.to_string();

            // Try to resolve the enum
            if let Some(enum_id) = self.resolve_in_scope(&enum_name) {
                // Extract enum info first to avoid borrow issues
                let enum_info = if let Some(SymbolInfo::Enum {
                    variants,
                    name: stored_enum_name,
                    ..
                }) = self.module().symbol_table.get(enum_id)
                {
                    if let Some(EnumVariant::Struct(variant_fields)) = variants.get(&variant_name) {
                        Some((stored_enum_name.clone(), variant_fields.clone()))
                    } else {
                        None
                    }
                } else {
                    None
                };

                if let Some((stored_enum_name, variant_fields)) = enum_info {
                    // Analyze the fields (no longer borrowing from symbol table)
                    let fields: Vec<(String, ResolvedExpression)> = expr
                        .fields
                        .iter()
                        .map(|field| {
                            let field_name = match &field.member {
                                syn::Member::Named(ident) => ident.to_string(),
                                syn::Member::Unnamed(idx) => idx.index.to_string(),
                            };

                            // Look up expected type for this field
                            let expected_type = variant_fields
                                .iter()
                                .find(|(name, _)| *name == field_name)
                                .map(|(_, ty)| ty);

                            let field_expr =
                                self.analyze_expr_with_expected(&field.expr, expected_type);

                            (field_name, field_expr)
                        })
                        .collect();

                    // Build the enum type
                    let enum_type = ResolvedType::Named(NamedType {
                        name: stored_enum_name.clone(),
                        id: enum_id,
                        module: self.module().id,
                    });

                    return (
                        ResolvedExpressionKind::EnumVariantLiteral {
                            enum_id,
                            enum_name: stored_enum_name,
                            variant_name,
                            variant_kind: EnumVariantKind::Struct(fields),
                        },
                        enum_type,
                    );
                }
            }

            // If we get here, it's not an enum variant we recognize
            self.emit_error("Complex paths for struct literals are not yet supported");
            return (
                ResolvedExpressionKind::Literal(crate::semantic::ResolvedLiteral::Unit),
                ResolvedType::Unknown,
            );
        } else {
            self.emit_error("Complex paths for struct literals are not yet supported");
            // Return a placeholder on error.
            return (
                ResolvedExpressionKind::Literal(crate::semantic::ResolvedLiteral::Unit),
                ResolvedType::Unknown,
            );
        };

        // Handle Self type - resolve to the current impl's type
        let actual_struct_name = if struct_name == "Self" {
            if let Some(self_type_name) = self.current_self_type_name() {
                self_type_name.to_string()
            } else {
                self.emit_error("Cannot use `Self` outside of an impl block.".to_string());
                return (
                    ResolvedExpressionKind::Literal(crate::semantic::ResolvedLiteral::Unit),
                    ResolvedType::Unknown,
                );
            }
        } else {
            struct_name.clone()
        };

        let struct_id = self
            .resolve_in_scope(&actual_struct_name)
            .unwrap_or_else(|| {
                self.emit_error(format!(
                    "Cannot find struct `{}` in this scope.",
                    actual_struct_name
                ));
                SymbolId(usize::MAX)
            });

        // 2. Look up the struct's definition.
        let (struct_fields, struct_type) = if let Some(SymbolInfo::Struct { fields, .. }) =
            self.module().symbol_table.get(struct_id)
        {
            // Create the resolved type for the struct itself.
            let resolved_struct_type = ResolvedType::Named(NamedType {
                name: actual_struct_name.clone(),
                id: struct_id,
                // The token would be retrieved from the struct's SymbolInfo
                module: self.module().id,
            });
            (fields.clone(), resolved_struct_type)
        } else {
            self.emit_error(format!("`{}` is not a struct.", actual_struct_name));
            (vec![], ResolvedType::Unknown)
        };

        // 3. Analyze each provided field with expected type hints.
        let mut provided_field_names = HashSet::new();
        let fields: Vec<(String, ResolvedExpression)> = expr
            .fields
            .iter()
            .map(|field| {
                let field_name = match &field.member {
                    syn::Member::Named(ident) => ident.to_string(),
                    syn::Member::Unnamed(idx) => idx.index.to_string(),
                };
                provided_field_names.insert(field_name.clone());

                // Look up the expected type for this field (for bidirectional type inference)
                let expected_type = struct_fields
                    .iter()
                    .find(|(name, _)| *name == field_name)
                    .map(|(_, ty)| ty);

                // Analyze field expression with expected type hint
                let field_expr = self.analyze_expr_with_expected(&field.expr, expected_type);

                // 4. Perform type checking.
                if let Some(expected_ty) = expected_type {
                    if field_expr.resolved_type != *expected_ty
                        && field_expr.resolved_type != ResolvedType::Unknown
                    {
                        eprintln!(
                            "Error: Mismatched type for field `{}`. Expected `{:?}`, found `{:?}`.",
                            field_name, expected_ty, field_expr.resolved_type
                        );
                    }
                } else {
                    eprintln!(
                        "Error: Struct `{}` has no field named `{}`.",
                        struct_type, field_name
                    );
                }

                (field_name, field_expr)
            })
            .collect();

        // 5. Analyze the `..base` expression.
        let base = expr.rest.as_ref().map(|rest_expr| {
            let base_expr = self.analyze_expr(rest_expr);
            // The base must be of the same type as the struct being constructed.
            if base_expr.resolved_type != struct_type
                && base_expr.resolved_type != ResolvedType::Unknown
            {
                eprintln!(
                    "Error: Functional update base is of type `{:?}`, but must be of type `{:?}`",
                    base_expr.resolved_type, struct_type
                );
            }
            Box::new(base_expr)
        });

        // 6. Validate field completeness if there's no `..base`.
        if base.is_none() {
            for (expected_field, _) in &struct_fields {
                if !provided_field_names.contains(expected_field) {
                    self.emit_error(format!(
                        "Field `{}` is missing from struct literal.",
                        expected_field
                    ));
                }
            }
        }

        // 7. Construct the final IR node.
        let kind = ResolvedExpressionKind::StructLiteral {
            struct_id,
            fields,
            base,
        };

        (kind, struct_type)
    }
}

// Helper for displaying the type name
impl std::fmt::Display for ResolvedType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use crate::registry::PrimitiveType;
        match self {
            ResolvedType::Named(n) => write!(f, "{}", n.name),
            ResolvedType::Primitive(p) => match p {
                PrimitiveType::String => write!(f, "String"),
                PrimitiveType::Char => write!(f, "char"),
                PrimitiveType::Bool => write!(f, "bool"),
                PrimitiveType::Number => write!(f, "{{number}}"),
                PrimitiveType::BigInt => write!(f, "{{integer}}"),
            },
            ResolvedType::Generic(g) => {
                write!(f, "{}<", g.base.name)?;
                for (i, p) in g.params.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", p)?;
                }
                write!(f, ">")
            }
            ResolvedType::Tuple(elems) => {
                write!(f, "(")?;
                for (i, e) in elems.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", e)?;
                }
                write!(f, ")")
            }
            ResolvedType::Reference(r) => write!(f, "&{}", r.element_type),
            ResolvedType::Function(func) => {
                write!(f, "fn(")?;
                for (i, p) in func.param_types.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", p)?;
                }
                write!(f, ") -> {}", func.return_type)
            }
            ResolvedType::Array {
                element_type,
                length,
            } => write!(f, "[{}; {}]", element_type, length),
            ResolvedType::Slice(elem) => write!(f, "[{}]", elem),
            ResolvedType::Unit => write!(f, "()"),
            ResolvedType::Never => write!(f, "!"),
            ResolvedType::Unknown => write!(f, "{{unknown}}"),
            ResolvedType::QualifiedAssociatedType {
                generic_name,
                assoc_type_name,
            } => write!(f, "{}::{}", generic_name, assoc_type_name),
        }
    }
}

impl std::fmt::Display for crate::registry::GenericParam {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            crate::registry::GenericParam::Type(t) => write!(f, "{}", t),
            crate::registry::GenericParam::Lifetime(l) => write!(f, "'{}", l),
            crate::registry::GenericParam::Const(c) => write!(f, "{}", c),
        }
    }
}
