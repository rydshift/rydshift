//! # Semantic Analyzer: Closure Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Closure` variants.

use crate::semantic::{
    FunctionType, ResolvedExpressionKind, ResolvedType, SemanticAnalyzer,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes a closure expression (e.g., `|a, b| a + b`).
    ///
    /// This is a complex analysis that involves:
    /// 1.  Creating a new scope for the closure's body.
    /// 2.  Analyzing the closure's parameters. If types are explicit, they are resolved.
    ///     If not, they are inferred from the surrounding context (e.g., a function parameter).
    /// 3.  Analyzing the closure's body expression within the new scope.
    /// 4.  Determining the closure's return type. If explicit (`-> T`), it's resolved.
    ///     Otherwise, it's inferred from the type of the body expression.
    /// 5.  Constructing the `ResolvedType::Function` to represent the closure's signature.
    /// 6.  Constructing the `ResolvedExpressionKind::Closure` IR node.
    /// 7.  Analyzing variables captured from the environment.
    pub(super) fn analyze_expr_closure(
        &mut self,
        expr: &syn::ExprClosure,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        self.analyze_expr_closure_with_expected(expr, None)
    }

    /// Analyzes a closure expression with optional expected type hint.
    /// This enables bidirectional type inference for closure parameters and return type.
    pub(super) fn analyze_expr_closure_with_expected(
        &mut self,
        expr: &syn::ExprClosure,
        expected: Option<&ResolvedType<'id>>,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // Extract expected parameter types and return type from function type if available
        let (expected_param_types, expected_return_type): (Option<&[ResolvedType<'id>]>, Option<&ResolvedType<'id>>) =
            match expected {
                Some(ResolvedType::Function(func_type)) => {
                    (Some(func_type.param_types.as_slice()), Some(func_type.return_type.as_ref()))
                }
                _ => (None, None),
            };

        // 1. Create a new scope for the closure's parameters and body.
        self.enter_scope(crate::semantic::ScopeKind::Closure);

        // 2. Push a FnContext for the closure so return type validation works
        let closure_return_type = expected_return_type.cloned().unwrap_or(ResolvedType::Unknown);
        let is_async = expr.asyncness.is_some();
        self.enter_function(closure_return_type, is_async, false);

        // 3. Analyze the parameters with expected types
        let params: Vec<_> = expr
            .inputs
            .iter()
            .enumerate()
            .map(|(i, pat)| {
                let expected_param = expected_param_types.and_then(|p| p.get(i));
                if let Some(expected_ty) = expected_param {
                    self.analyze_pattern_with_type(pat, expected_ty)
                } else {
                    self.analyze_pattern(pat)
                }
            })
            .collect();

        let param_types: Vec<_> = params
            .iter()
            .map(|p| self.get_pattern_type(p)) // A helper to extract type from pattern
            .collect();

        // 4. Analyze the closure's body.
        let body = self.analyze_expr(&expr.body);

        // 5. Determine the return type.
        let return_type = match &expr.output {
            syn::ReturnType::Default => {
                // Use expected return type if available and body type is Unknown
                if body.resolved_type == ResolvedType::Unknown {
                    expected_return_type.cloned().unwrap_or_else(|| body.resolved_type.clone())
                } else {
                    body.resolved_type.clone()
                }
            }
            syn::ReturnType::Type(_, ty) => self.resolve_type(ty),  // Explicit return type
        };

        // Pop the closure's FnContext
        self.leave_function();

        // Restore the parent scope.
        self.leave_scope();

        // 6. The resolved type of the expression is a function pointer type.
        // Generate parameter names from patterns
        let param_names: Vec<String> = params
            .iter()
            .enumerate()
            .map(|(i, p)| {
                if let crate::semantic::ResolvedPattern::Identifier { name, .. } = p {
                    name.clone()
                } else {
                    format!("arg{}", i)
                }
            })
            .collect();

        let resolved_type = ResolvedType::Function(FunctionType {
            param_names,
            param_types,
            return_type: Box::new(return_type.clone()),
        });

        // 6. Construct the final IR node.
        let kind = ResolvedExpressionKind::Closure {
            params,
            body: Box::new(body),
            return_type,
        };

        (kind, resolved_type)
    }

    /// Recursively extracts the full resolved type from a pattern.
    /// This is crucial for determining the type of a parameter when destructuring is used.
    fn get_pattern_type(
        &self,
        pattern: &crate::semantic::ResolvedPattern<'id>,
    ) -> ResolvedType<'id> {
        use crate::semantic::{PrimitiveType, ResolvedPattern, ResolvedType};
        match pattern {
            ResolvedPattern::Identifier { id, .. } => {
                if let Some(crate::semantic::SymbolInfo::Variable { ty, .. }) =
                    self.module().symbol_table.get(*id)
                {
                    ty.clone()
                } else {
                    ResolvedType::Unknown
                }
            }
            ResolvedPattern::Tuple(subpatterns) => {
                let elem_types = subpatterns
                    .iter()
                    .map(|p| self.get_pattern_type(p))
                    .collect();
                ResolvedType::Tuple(elem_types)
            }
            ResolvedPattern::Struct { struct_id, .. } => {
                if let Some(crate::semantic::SymbolInfo::Struct { name, .. }) =
                    self.module().symbol_table.get(*struct_id)
                {
                    // A full implementation would reconstruct the generic type here.
                    ResolvedType::Named(crate::semantic::NamedType {
                        name: name.clone(),
                        id: *struct_id,
                        token: self.module().id,
                    })
                } else {
                    ResolvedType::Unknown
                }
            }
            ResolvedPattern::TupleStruct { struct_name, .. } => {
                // Return a named type for the tuple struct
                ResolvedType::Named(crate::semantic::NamedType {
                    name: struct_name.clone(),
                    id: crate::semantic::SymbolId(0), // placeholder
                    token: self.module().id,
                })
            }
            ResolvedPattern::Literal(lit) => match lit {
                crate::semantic::ResolvedLiteral::String(_) => {
                    ResolvedType::Primitive(PrimitiveType::String)
                }
                crate::semantic::ResolvedLiteral::Char(_) => {
                    ResolvedType::Primitive(PrimitiveType::Char)
                }
                crate::semantic::ResolvedLiteral::Number(_) => {
                    ResolvedType::Primitive(PrimitiveType::Number)
                }
                crate::semantic::ResolvedLiteral::BigInt(_) => {
                    ResolvedType::Primitive(PrimitiveType::BigInt)
                }
                crate::semantic::ResolvedLiteral::Bool(_) => {
                    ResolvedType::Primitive(PrimitiveType::Bool)
                }
                crate::semantic::ResolvedLiteral::Unit => ResolvedType::Unit,
                crate::semantic::ResolvedLiteral::Null => ResolvedType::Unit,
            },
            ResolvedPattern::Wildcard => ResolvedType::Unknown,
            ResolvedPattern::At { subpattern, .. } => self.get_pattern_type(subpattern),
            ResolvedPattern::Range { start, .. } => start.resolved_type.clone(),
            ResolvedPattern::Or(patterns) => patterns
                .first()
                .map_or(ResolvedType::Unknown, |p| self.get_pattern_type(p)),
            ResolvedPattern::Slice { front, .. } => {
                let element_type = front
                    .first()
                    .map_or(ResolvedType::Unknown, |p| self.get_pattern_type(p));
                ResolvedType::Slice(Box::new(element_type))
            }
            ResolvedPattern::EnumVariant { enum_name, .. } => {
                // Return unknown for now - would need to look up the enum type
                ResolvedType::Named(crate::semantic::NamedType {
                    name: enum_name.clone(),
                    id: crate::semantic::SymbolId(0), // placeholder
                    token: self.module().id,
                })
            }
        }
    }

    /// Extracts the primary name from a pattern, if it has one.
    fn get_pattern_name(
        &self,
        pattern: &crate::semantic::ResolvedPattern<'id>,
    ) -> Option<String> {
        use crate::semantic::ResolvedPattern;
        match pattern {
            ResolvedPattern::Identifier { name, .. } => Some(name.clone()),
            ResolvedPattern::At { name, .. } => Some(name.clone()),
            _ => None,
        }
    }
}
