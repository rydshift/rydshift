use crate::registry::{GenericParam, ResolvedType, SemanticAnalyzer, SymbolInfo};
use crate::semantic::{EnumVariantPattern, ResolvedLiteral, ResolvedPattern};
use syn;

impl<'a> SemanticAnalyzer<'a> {
    /// Analyze a pattern with a known type hint.
    /// This is used for for-loop patterns where we know the iterator item type.
    pub(crate) fn analyze_pattern_with_type(
        &mut self,
        pat: &syn::Pat,
        type_hint: &ResolvedType,
    ) -> ResolvedPattern {
        match (pat, type_hint) {
            // Simple identifier pattern with known type
            (syn::Pat::Ident(pat_ident), _) if !matches!(type_hint, ResolvedType::Unknown) => {
                let name = pat_ident.ident.to_string();
                let is_ref = pat_ident.by_ref.is_some();
                let is_mut = pat_ident.mutability.is_some();

                // Create a new variable with the known type
                let info = SymbolInfo::Variable {
                    name: name.clone(),
                    ty: type_hint.clone(),
                };
                let id = self.module_mut().symbol_table.add(info);

                // Get potentially renamed output name (handles shadowing)
                let output_name = self.define_in_scope(name, id);

                // Update the symbol table with the output name
                if let Some(SymbolInfo::Variable { name: n, .. }) =
                    self.module_mut().symbol_table.get_mut(id)
                {
                    *n = output_name.clone();
                }

                if let Some((_, subpattern)) = &pat_ident.subpat {
                    let subpat = self.analyze_pattern(subpattern);
                    return ResolvedPattern::At {
                        id,
                        name: output_name,
                        subpattern: Box::new(subpat),
                    };
                }

                ResolvedPattern::Identifier {
                    name: output_name,
                    id,
                    is_ref,
                    is_mut,
                }
            }
            // Tuple pattern with tuple type - extract element types
            (syn::Pat::Tuple(pat_tuple), ResolvedType::Tuple(element_types)) => {
                let patterns: Vec<_> = pat_tuple
                    .elems
                    .iter()
                    .zip(
                        element_types
                            .iter()
                            .chain(std::iter::repeat(&ResolvedType::Unknown)),
                    )
                    .map(|(p, ty)| self.analyze_pattern_with_type(p, ty))
                    .collect();
                ResolvedPattern::Tuple(patterns)
            }
            // Tuple-struct pattern matched against an enum value:
            //   `Ok(n)` against `Result<i32, E>` → bind n: i32
            //   `Some(x)` against `Option<T>`     → bind x: T
            //   `Err(e)` against `Result<T, E>`  → bind e: E
            (syn::Pat::TupleStruct(pat_ts), _) => {
                if let Some((enum_name, variant_name)) =
                    self.resolve_enum_variant_path(&pat_ts.path)
                    && let Some(field_types) =
                        prelude_variant_field_types(&enum_name, &variant_name, type_hint)
                {
                    let patterns: Vec<_> = pat_ts
                        .elems
                        .iter()
                        .zip(
                            field_types
                                .iter()
                                .chain(std::iter::repeat(&ResolvedType::Unknown)),
                        )
                        .map(|(p, ty)| self.analyze_pattern_with_type(p, ty))
                        .collect();
                    return ResolvedPattern::EnumVariant {
                        enum_name,
                        variant_name,
                        variant_pattern: EnumVariantPattern::Tuple(patterns),
                    };
                }
                self.analyze_pattern(pat)
            }
            // Fallback to regular analysis
            _ => self.analyze_pattern(pat),
        }
    }

    pub(crate) fn analyze_pattern(&mut self, pat: &syn::Pat) -> ResolvedPattern {
        match pat {
            syn::Pat::Ident(pat_ident) => {
                let name = pat_ident.ident.to_string();
                let is_ref = pat_ident.by_ref.is_some();
                let is_mut = pat_ident.mutability.is_some();

                // Create a new variable in the symbol table (initially with original name)
                let info = SymbolInfo::Variable {
                    name: name.clone(),
                    ty: ResolvedType::Unknown,
                };
                let id = self.module_mut().symbol_table.add(info);

                // Get potentially renamed output name (handles shadowing)
                let output_name = self.define_in_scope(name, id);

                // Update the symbol table with the output name
                if let Some(SymbolInfo::Variable { name: n, .. }) =
                    self.module_mut().symbol_table.get_mut(id)
                {
                    *n = output_name.clone();
                }

                // Check for subpattern (e.g., `name @ Some(_)`)
                if let Some((_, subpattern)) = &pat_ident.subpat {
                    let subpat = self.analyze_pattern(subpattern);
                    return ResolvedPattern::At {
                        id,
                        name: output_name,
                        subpattern: Box::new(subpat),
                    };
                }

                ResolvedPattern::Identifier {
                    name: output_name,
                    id,
                    is_ref,
                    is_mut,
                }
            }
            syn::Pat::Tuple(pat_tuple) => {
                let patterns: Vec<_> = pat_tuple
                    .elems
                    .iter()
                    .map(|p| self.analyze_pattern(p))
                    .collect();
                ResolvedPattern::Tuple(patterns)
            }
            syn::Pat::Wild(_) => ResolvedPattern::Wildcard,
            syn::Pat::Lit(pat_lit) => {
                let (resolved_lit, _) = self.analyze_expr_lit(&pat_lit.lit);
                if let crate::semantic::ResolvedExpressionKind::Literal(l) = resolved_lit {
                    return ResolvedPattern::Literal(l);
                }
                ResolvedPattern::Wildcard
            }
            syn::Pat::Or(pat_or) => {
                let patterns: Vec<_> = pat_or
                    .cases
                    .iter()
                    .map(|p| self.analyze_pattern(p))
                    .collect();
                ResolvedPattern::Or(patterns)
            }
            syn::Pat::Range(pat_range) => {
                let start = pat_range
                    .start
                    .as_ref()
                    .map(|e| Box::new(self.analyze_expr(e)))
                    .unwrap_or_else(|| {
                        Box::new(crate::semantic::ResolvedExpression {
                            kind: crate::semantic::ResolvedExpressionKind::Literal(
                                ResolvedLiteral::Unit,
                            ),
                            resolved_type: ResolvedType::Unknown,
                        })
                    });
                let end = pat_range
                    .end
                    .as_ref()
                    .map(|e| Box::new(self.analyze_expr(e)))
                    .unwrap_or_else(|| {
                        Box::new(crate::semantic::ResolvedExpression {
                            kind: crate::semantic::ResolvedExpressionKind::Literal(
                                ResolvedLiteral::Unit,
                            ),
                            resolved_type: ResolvedType::Unknown,
                        })
                    });
                let inclusive = matches!(pat_range.limits, syn::RangeLimits::Closed(_));
                ResolvedPattern::Range {
                    start,
                    end,
                    inclusive,
                }
            }
            syn::Pat::Struct(pat_struct) => {
                // First, try to resolve as an enum struct variant (like Message::Move { x, y })
                if let Some((enum_name, variant_name)) =
                    self.resolve_enum_variant_path(&pat_struct.path)
                {
                    let fields: Vec<_> = pat_struct
                        .fields
                        .iter()
                        .map(|field| {
                            let field_name = match &field.member {
                                syn::Member::Named(ident) => ident.to_string(),
                                syn::Member::Unnamed(idx) => idx.index.to_string(),
                            };
                            let pattern = self.analyze_pattern(&field.pat);
                            (field_name, pattern)
                        })
                        .collect();

                    return ResolvedPattern::EnumVariant {
                        enum_name,
                        variant_name,
                        variant_pattern: EnumVariantPattern::Struct(fields),
                    };
                }

                // Otherwise, try to resolve the struct type
                let struct_name = pat_struct
                    .path
                    .segments
                    .last()
                    .map(|s| s.ident.to_string())
                    .unwrap_or_default();
                let struct_id = self
                    .resolve_in_scope(&struct_name)
                    .unwrap_or(crate::registry::SymbolId(0)); // placeholder

                let fields: Vec<_> = pat_struct
                    .fields
                    .iter()
                    .map(|field| {
                        let field_name = match &field.member {
                            syn::Member::Named(ident) => ident.to_string(),
                            syn::Member::Unnamed(idx) => idx.index.to_string(),
                        };
                        let pattern = self.analyze_pattern(&field.pat);
                        (field_name, pattern)
                    })
                    .collect();

                let has_rest = pat_struct.rest.is_some();

                ResolvedPattern::Struct {
                    struct_id,
                    fields,
                    has_rest,
                }
            }
            syn::Pat::Slice(pat_slice) => {
                // Handle slice patterns like [first, rest @ ..], [first, .., last], [a, b, c]
                let mut front = Vec::new();
                let mut middle = None;
                let mut back = Vec::new();
                let mut seen_rest = false;

                for elem in &pat_slice.elems {
                    match elem {
                        syn::Pat::Rest(_) => {
                            // This is a `..` without binding
                            seen_rest = true;
                        }
                        syn::Pat::Ident(pat_ident) if pat_ident.subpat.is_some() => {
                            // This is `rest @ ..` pattern
                            if let Some((_, subpat)) = &pat_ident.subpat {
                                if matches!(**subpat, syn::Pat::Rest(_)) {
                                    // Create a variable for the rest binding
                                    let name = pat_ident.ident.to_string();
                                    let info = SymbolInfo::Variable {
                                        name: name.clone(),
                                        ty: ResolvedType::Unknown,
                                    };
                                    let id = self.module_mut().symbol_table.add(info);

                                    // Get potentially renamed output name (handles shadowing)
                                    let output_name = self.define_in_scope(name, id);

                                    // Update the symbol table with the output name
                                    if let Some(SymbolInfo::Variable { name: n, .. }) =
                                        self.module_mut().symbol_table.get_mut(id)
                                    {
                                        *n = output_name;
                                    }

                                    middle = Some(id);
                                    seen_rest = true;
                                } else {
                                    // Regular pattern with subpattern
                                    let p = self.analyze_pattern(elem);
                                    if seen_rest {
                                        back.push(p);
                                    } else {
                                        front.push(p);
                                    }
                                }
                            }
                        }
                        _ => {
                            let p = self.analyze_pattern(elem);
                            if seen_rest {
                                back.push(p);
                            } else {
                                front.push(p);
                            }
                        }
                    }
                }

                ResolvedPattern::Slice {
                    front,
                    middle,
                    back,
                }
            }
            syn::Pat::TupleStruct(pat_ts) => {
                // This could be an enum tuple variant like Some(x) or a tuple struct
                let path = &pat_ts.path;
                let patterns: Vec<_> = pat_ts
                    .elems
                    .iter()
                    .map(|p| self.analyze_pattern(p))
                    .collect();

                // Check if this is an enum variant
                if let Some((enum_name, variant_name)) = self.resolve_enum_variant_path(path) {
                    return ResolvedPattern::EnumVariant {
                        enum_name,
                        variant_name,
                        variant_pattern: EnumVariantPattern::Tuple(patterns),
                    };
                }

                // Check if this is a tuple struct pattern
                if let Some(struct_name) = self.resolve_tuple_struct_path(path) {
                    return ResolvedPattern::TupleStruct {
                        struct_name,
                        patterns,
                    };
                }

                // Otherwise treat as regular tuple pattern
                ResolvedPattern::Tuple(patterns)
            }
            syn::Pat::Path(pat_path) => {
                // This could be a unit enum variant like `None` or `Quit`
                let path = &pat_path.path;

                // Check if this is an enum variant
                if let Some((enum_name, variant_name)) = self.resolve_enum_variant_path(path) {
                    return ResolvedPattern::EnumVariant {
                        enum_name,
                        variant_name,
                        variant_pattern: EnumVariantPattern::Unit,
                    };
                }

                // Otherwise treat as wildcard (could be a constant or other path)
                ResolvedPattern::Wildcard
            }
            syn::Pat::Rest(_) => ResolvedPattern::Wildcard,
            syn::Pat::Reference(pat_ref) => {
                // Just analyze the inner pattern
                self.analyze_pattern(&pat_ref.pat)
            }
            syn::Pat::Type(pat_type) => {
                // This is a typed pattern like `x: i32` in closures
                // First resolve the type
                let resolved_type = self.resolve_type(&pat_type.ty);

                // Then analyze the inner pattern, but update its type
                match &*pat_type.pat {
                    syn::Pat::Ident(pat_ident) => {
                        let name = pat_ident.ident.to_string();
                        let is_ref = pat_ident.by_ref.is_some();
                        let is_mut = pat_ident.mutability.is_some();

                        // Create a symbol with the explicit type
                        let info = SymbolInfo::Variable {
                            name: name.clone(),
                            ty: resolved_type,
                        };
                        let id = self.module_mut().symbol_table.add(info);

                        // Get potentially renamed output name (handles shadowing)
                        let output_name = self.define_in_scope(name, id);

                        // Update the symbol table with the output name
                        if let Some(SymbolInfo::Variable { name: n, .. }) =
                            self.module_mut().symbol_table.get_mut(id)
                        {
                            *n = output_name.clone();
                        }

                        ResolvedPattern::Identifier {
                            name: output_name,
                            id,
                            is_ref,
                            is_mut,
                        }
                    }
                    _ => {
                        // For other patterns with types, just analyze the inner pattern
                        self.analyze_pattern(&pat_type.pat)
                    }
                }
            }
            _ => ResolvedPattern::Wildcard,
        }
    }

    /// Try to resolve a path as an enum variant.
    /// Returns Some((enum_name, variant_name)) if it's an enum variant,
    /// None otherwise.
    fn resolve_enum_variant_path(&self, path: &syn::Path) -> Option<(String, String)> {
        // Case 1: Two-segment path like `Option::Some` or `Message::Quit`
        if path.segments.len() == 2 {
            let enum_name = path.segments[0].ident.to_string();
            let variant_name = path.segments[1].ident.to_string();

            // Check if the first segment is an enum type
            if let Some(id) = self.resolve_in_scope(&enum_name)
                && let Some(SymbolInfo::Enum { variants, .. }) = self.module().symbol_table.get(id)
                && variants.contains_key(&variant_name)
            {
                return Some((enum_name, variant_name));
            }
        }

        // Case 2: Single-segment path like `Some` or `None` (common enum prelude names)
        // These are typically from Option/Result which are in prelude
        if path.segments.len() == 1 {
            let name = path.segments[0].ident.to_string();

            // Check common prelude enum variants
            match name.as_str() {
                "Some" | "None" => return Some(("Option".to_string(), name)),
                "Ok" | "Err" => return Some(("Result".to_string(), name)),
                _ => {
                    // Check if this name is a variant of any enum in scope
                    // This would require iterating all enums, which is expensive
                    // For now, just check if it looks like a variant (starts with uppercase)
                    if name.chars().next().is_some_and(|c| c.is_uppercase()) {
                        // Could be a variant - check all enums in scope
                        // For simplicity, we'll assume unqualified variants are from
                        // an enum that's contextually obvious
                        // This is a heuristic that works for most cases
                    }
                }
            }
        }

        None
    }

    /// Try to resolve a path as a tuple struct.
    /// Returns Some(struct_name) if it's a tuple struct, None otherwise.
    fn resolve_tuple_struct_path(&self, path: &syn::Path) -> Option<String> {
        // Single-segment path like `Point`
        if path.segments.len() == 1 {
            let name = path.segments[0].ident.to_string();

            // Check if this name resolves to a struct in scope
            if let Some(id) = self.resolve_in_scope(&name)
                && let Some(SymbolInfo::Struct { name, fields, .. }) =
                    self.module().symbol_table.get(id)
            {
                // Check if it's a tuple struct by checking if first field is "0"
                if fields
                    .first()
                    .is_some_and(|(field_name, _)| field_name == "0")
                {
                    return Some(name.clone());
                }
            }
        }

        None
    }
}

/// For a prelude enum variant pattern like `Ok(n)` matched against a known
/// enum type like `Result<i32, String>`, return the field types the variant
/// will bind. For `Ok` → `[i32]`, for `Err` → `[String]`, for `Some` → `[T]`.
///
/// Returns `None` for non-prelude enums or when the type hint doesn't match.
fn prelude_variant_field_types(
    enum_name: &str,
    variant_name: &str,
    type_hint: &ResolvedType,
) -> Option<Vec<ResolvedType>> {
    let ResolvedType::Generic(generic) = type_hint else {
        return None;
    };
    if generic.base.name != enum_name {
        return None;
    }

    let type_param = |idx: usize| -> Option<ResolvedType> {
        match generic.params.get(idx)? {
            GenericParam::Type(t) => Some(t.clone()),
            _ => None,
        }
    };

    match (enum_name, variant_name) {
        ("Result", "Ok") => Some(vec![type_param(0)?]),
        ("Result", "Err") => Some(vec![type_param(1)?]),
        ("Option", "Some") => Some(vec![type_param(0)?]),
        ("Option", "None") => Some(vec![]),
        _ => None,
    }
}
