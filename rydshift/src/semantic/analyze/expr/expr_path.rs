use crate::semantic::{
    EnumVariant, EnumVariantKind, ResolvedExpressionKind, ResolvedLiteral, ResolvedType,
    SemanticAnalyzer, SymbolInfo,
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
                        token: self.module().id,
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
            if let Some(id) = self.resolve_in_scope(&name)
                && let Some(info) = self.module().symbol_table.get(id)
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
                self.current_self_type_name().map(|s| s.to_string())
            } else {
                Some(type_name.clone())
            };

            // Try to resolve as an enum variant
            if let Some(type_id) = self.resolve_in_scope(&type_name)
                && let Some(SymbolInfo::Enum { name: enum_name, variants, .. }) =
                    self.module().symbol_table.get(type_id)
            {
                // Check if the second segment is a variant name
                if let Some(variant) = variants.get(&method_name) {
                    // For enum variants, we return the enum type
                    let ty = ResolvedType::Named(crate::semantic::NamedType {
                        name: enum_name.clone(),
                        id: type_id,
                        token: self.module().id,
                    });

                    let variant_kind = match variant {
                        EnumVariant::Unit => EnumVariantKind::Unit,
                        EnumVariant::Tuple(_) => {
                            // Tuple variants without arguments - will be called with args later
                            EnumVariantKind::Unit
                        }
                        EnumVariant::Struct(_) => {
                            // Struct variants without fields - will be constructed with fields later
                            EnumVariantKind::Unit
                        }
                    };

                    return (
                        ResolvedExpressionKind::EnumVariantLiteral {
                            enum_id: type_id,
                            enum_name: enum_name.clone(),
                            variant_name: method_name.clone(),
                            variant_kind,
                        },
                        ty,
                    );
                }
            }

            // Try to resolve as a static/associated method call like Calculator::new
            if let Some(actual_type_name) = resolved_type_name {
                // Methods are registered with qualified names like "Calculator::new"
                let qualified_name = format!("{}::{}", actual_type_name, method_name);
                if let Some(id) = self.resolve_in_scope(&qualified_name)
                    && let Some(info) = self.module().symbol_table.get(id)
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

        // Handle longer stdlib paths like std::f64::consts::PI
        if path.segments.len() >= 3 {
            let last_segment = path.segments.last().unwrap().ident.to_string();
            let second_last = path.segments.get(path.segments.len() - 2).map(|s| s.ident.to_string());
            let third_last = path.segments.get(path.segments.len() - 3).map(|s| s.ident.to_string());

            // Check for std::f64::consts::PI pattern
            if matches!(third_last.as_deref(), Some("f64" | "f32"))
                && matches!(second_last.as_deref(), Some("consts"))
                && let Some((kind, ty)) = self.try_std_constant("f64", &last_segment) {
                    return (kind, ty);
                }
        }

        // Try registry lookup for constants (any multi-segment path)
        if path.segments.len() >= 2 {
            let full_path: String = path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect::<Vec<_>>()
                .join("::");

            // Check registry for constants - clone the type to avoid borrow issues
            let const_type = self
                .project
                .registry
                .as_ref()
                .and_then(|r| r.get_by_path(&full_path))
                .and_then(|item| {
                    if let crate::registry::RegistryItem::Constant(const_def) = item {
                        Some(const_def.ty.clone())
                    } else {
                        None
                    }
                });

            if let Some(type_ref) = const_type {
                let return_type = self.convert_type_ref_to_resolved(&type_ref);
                return (
                    ResolvedExpressionKind::StdConstant {
                        path: full_path,
                    },
                    return_type,
                );
            }
        }

        // Fallback: couldn't resolve the path
        (
            ResolvedExpressionKind::Literal(ResolvedLiteral::Unit),
            ResolvedType::Unknown,
        )
    }
}
