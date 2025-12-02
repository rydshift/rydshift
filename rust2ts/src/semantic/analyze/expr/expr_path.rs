use crate::semantic::{
    ResolvedExpressionKind, ResolvedLiteral, ResolvedType, SemanticAnalyzer, SymbolInfo,
};

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(super) fn analyze_expr_path(
        &mut self,
        expr: &syn::ExprPath,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        use crate::semantic::{GenericParam, GenericType, NamedType, SymbolId};

        // Get the path segments
        let path = &expr.path;

        // Simple case: single-segment path (variable or function name)
        if path.segments.len() == 1 {
            let name = path.segments[0].ident.to_string();

            // Handle `None` as a special prelude enum variant
            if name == "None" {
                let option_type = ResolvedType::Generic(GenericType {
                    base: Box::new(NamedType {
                        name: "Option".to_string(),
                        id: SymbolId::stdlib_placeholder(),
                        token: self.module.id,
                    }),
                    params: vec![GenericParam::Type(ResolvedType::Unknown)],
                });
                return (
                    ResolvedExpressionKind::PreludeEnumVariant {
                        enum_name: "Option".to_string(),
                        variant_name: "None".to_string(),
                        args: vec![],
                    },
                    option_type,
                );
            }

            // Try to resolve as a variable in scope
            if let Some(id) = self
                .current_scope
                .resolve(&name, &self.generic_context_stack)
                && let Some(info) = self.module.symbol_table.get(id)
            {
                let ty = match info {
                    SymbolInfo::Variable { ty, .. } => ty.clone(),
                    SymbolInfo::Function { signature, .. } => {
                        ResolvedType::Function(signature.clone())
                    }
                    SymbolInfo::GenericParam { .. } => ResolvedType::Unknown,
                    _ => ResolvedType::Unknown,
                };
                return (ResolvedExpressionKind::Variable(id), ty);
            }
        }

        // Multi-segment path: could be an enum variant like Message::Quit
        // or a static method call like Calculator::new
        if path.segments.len() == 2 {
            let type_name = path.segments[0].ident.to_string();
            let method_name = path.segments[1].ident.to_string();

            // Handle Self::method() calls
            let resolved_type_name = if type_name == "Self" {
                // Get the current self type from the impl context
                self.current_self_type_name.clone()
            } else {
                Some(type_name.clone())
            };

            // Try to resolve as an enum variant
            if let Some(type_id) = self
                .current_scope
                .resolve(&type_name, &self.generic_context_stack)
                && let Some(SymbolInfo::Enum { .. }) = self.module.symbol_table.get(type_id)
            {
                // For enum variants, we return the enum type
                let ty = ResolvedType::Named(crate::semantic::NamedType {
                    name: type_name,
                    id: type_id,
                    token: self.module.id,
                });
                return (ResolvedExpressionKind::Variable(type_id), ty);
            }

            // Try to resolve as a static/associated method call like Calculator::new
            if let Some(actual_type_name) = resolved_type_name {
                // Methods are registered with qualified names like "Calculator::new"
                let qualified_name = format!("{}::{}", actual_type_name, method_name);
                if let Some(id) = self
                    .current_scope
                    .resolve(&qualified_name, &self.generic_context_stack)
                    && let Some(info) = self.module.symbol_table.get(id)
                    && let SymbolInfo::Function { signature, .. } = info
                {
                    return (
                        ResolvedExpressionKind::Variable(id),
                        ResolvedType::Function(signature.clone()),
                    );
                }
            }

            // Handle stdlib constants like SystemTime::UNIX_EPOCH
            if let Some((kind, ty)) = self.try_std_constant(&type_name, &method_name) {
                return (kind, ty);
            }
        }

        // Fallback: couldn't resolve the path
        (
            ResolvedExpressionKind::Literal(ResolvedLiteral::Unit),
            ResolvedType::Unknown,
        )
    }
}
