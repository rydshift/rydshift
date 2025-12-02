use crate::semantic::{ResolvedLiteral, ResolvedPattern, ResolvedType, SemanticAnalyzer, SymbolInfo};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn analyze_pattern(&mut self, pat: &syn::Pat) -> ResolvedPattern<'id> {
        match pat {
            syn::Pat::Ident(pat_ident) => {
                let name = pat_ident.ident.to_string();
                let is_ref = pat_ident.by_ref.is_some();
                let is_mut = pat_ident.mutability.is_some();

                // Create a new variable in the symbol table
                let info = SymbolInfo::Variable {
                    name: name.clone(),
                    ty: ResolvedType::Unknown,
                };
                let id = self.module.symbol_table.add(info);
                let _ = self.current_scope.define(name.clone(), id);

                // Check for subpattern (e.g., `name @ Some(_)`)
                if let Some((_, subpattern)) = &pat_ident.subpat {
                    let subpat = self.analyze_pattern(subpattern);
                    return ResolvedPattern::At {
                        id,
                        name,
                        subpattern: Box::new(subpat),
                    };
                }

                ResolvedPattern::Identifier {
                    name,
                    id,
                    is_ref,
                    is_mut,
                }
            }
            syn::Pat::Tuple(pat_tuple) => {
                let patterns: Vec<_> = pat_tuple.elems.iter()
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
                let patterns: Vec<_> = pat_or.cases.iter()
                    .map(|p| self.analyze_pattern(p))
                    .collect();
                ResolvedPattern::Or(patterns)
            }
            syn::Pat::Range(pat_range) => {
                let start = pat_range.start.as_ref()
                    .map(|e| Box::new(self.analyze_expr(e)))
                    .unwrap_or_else(|| Box::new(crate::semantic::ResolvedExpression {
                        kind: crate::semantic::ResolvedExpressionKind::Literal(ResolvedLiteral::Unit),
                        resolved_type: ResolvedType::Unknown,
                    }));
                let end = pat_range.end.as_ref()
                    .map(|e| Box::new(self.analyze_expr(e)))
                    .unwrap_or_else(|| Box::new(crate::semantic::ResolvedExpression {
                        kind: crate::semantic::ResolvedExpressionKind::Literal(ResolvedLiteral::Unit),
                        resolved_type: ResolvedType::Unknown,
                    }));
                let inclusive = matches!(pat_range.limits, syn::RangeLimits::Closed(_));
                ResolvedPattern::Range { start, end, inclusive }
            }
            syn::Pat::Struct(pat_struct) => {
                // Try to resolve the struct type
                let struct_name = pat_struct.path.segments.last()
                    .map(|s| s.ident.to_string())
                    .unwrap_or_default();
                let struct_id = self.current_scope.resolve(&struct_name, &self.generic_context_stack)
                    .unwrap_or(crate::semantic::SymbolId(0)); // placeholder

                let fields: Vec<_> = pat_struct.fields.iter()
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

                ResolvedPattern::Struct { struct_id, fields, has_rest }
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
                                    let id = self.module.symbol_table.add(info);
                                    let _ = self.current_scope.define(name, id);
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

                ResolvedPattern::Slice { front, middle, back }
            }
            syn::Pat::TupleStruct(pat_ts) => {
                // Treat tuple structs like tuples for now
                let patterns: Vec<_> = pat_ts.elems.iter()
                    .map(|p| self.analyze_pattern(p))
                    .collect();
                ResolvedPattern::Tuple(patterns)
            }
            syn::Pat::Path(pat_path) => {
                // This could be an enum variant like `Some` or `None`
                // For now, treat it as wildcard
                let _ = pat_path;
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
                        let id = self.module.symbol_table.add(info);
                        let _ = self.current_scope.define(name.clone(), id);

                        ResolvedPattern::Identifier {
                            name,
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
}
