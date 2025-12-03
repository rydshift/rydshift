use crate::registry::{
    PrimitiveTypeRef, RegistryItem, TypeRef as RegistryTypeRef, TypeRegistry,
};
use crate::semantic::{
    GenericParam, GenericType, NamedType, PrimitiveType, ReferenceType, ResolvedType,
    SemanticAnalyzer, SymbolId, SymbolInfo,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn resolve_type(&mut self, ty: &syn::Type) -> ResolvedType<'id> {
        match ty {
            syn::Type::Path(type_path) => self.resolve_type_path(type_path),
            syn::Type::Tuple(tuple) => {
                let elements = tuple
                    .elems
                    .iter()
                    .map(|elem| self.resolve_type(elem))
                    .collect();
                ResolvedType::Tuple(elements)
            }
            syn::Type::Reference(type_ref) => {
                let inner = self.resolve_type(&type_ref.elem);
                // For now, we largely ignore lifetimes in the IR, but we could capture them
                ResolvedType::Reference(crate::semantic::ReferenceType {
                    element_type: Box::new(inner),
                    is_mutable: type_ref.mutability.is_some(),
                    lifetime: type_ref.lifetime.as_ref().map(|l| l.ident.to_string()),
                })
            }
            syn::Type::Array(array) => {
                let inner = self.resolve_type(&array.elem);
                // Length resolution is complex (requires const eval).
                // For now, we'll mark it as 0 or parse if literal.
                let length = if let syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Int(i),
                    ..
                }) = &array.len
                {
                    i.base10_parse().unwrap_or(0)
                } else {
                    0 // TODO: proper const eval
                };
                ResolvedType::Array {
                    element_type: Box::new(inner),
                    length,
                }
            }
            syn::Type::Slice(slice) => {
                let inner = self.resolve_type(&slice.elem);
                ResolvedType::Slice(Box::new(inner))
            }
            syn::Type::Never(_) => ResolvedType::Never,
            // Ptr, BareFn, etc.
            _ => ResolvedType::Unknown,
        }
    }

    fn resolve_type_path(&mut self, type_path: &syn::TypePath) -> ResolvedType<'id> {
        // Handle primitives and special types (only for simple identifiers without generics)
        if let Some(ident) = type_path.path.get_ident() {
            let name = ident.to_string();
            match name.as_str() {
                "bool" => return ResolvedType::Primitive(PrimitiveType::Bool),
                "char" => return ResolvedType::Primitive(PrimitiveType::Char),
                "str" | "String" => return ResolvedType::Primitive(PrimitiveType::String),
                "u8" | "u16" | "u32" | "usize" | "i8" | "i16" | "i32" | "isize" | "f32" | "f64" => {
                    return ResolvedType::Primitive(PrimitiveType::Number)
                }
                "u64" | "u128" | "i64" | "i128" => {
                    return ResolvedType::Primitive(PrimitiveType::BigInt)
                }
                // Handle Self type - resolve to the current self type in impl context
                "Self" => {
                    if let Some(self_type_name) = self.current_self_type_name().map(|s| s.to_string()) {
                        // Try to resolve the Self type to the actual named type
                        if let Some(id) = self.resolve_in_scope(&self_type_name) {
                            if let Some(info) = self.module.symbol_table.get(id) {
                                match info {
                                    SymbolInfo::Struct { name, .. }
                                    | SymbolInfo::Enum { name, .. } => {
                                        return ResolvedType::Named(NamedType {
                                            name: name.clone(),
                                            id,
                                            token: self.module.id,
                                        });
                                    }
                                    _ => {}
                                }
                            }
                        }
                        // Fall back to creating a named type with the self type name
                        return ResolvedType::Named(NamedType {
                            name: self_type_name.clone(),
                            id: crate::semantic::SymbolId::stdlib_placeholder(),
                            token: self.module.id,
                        });
                    }
                    return ResolvedType::Unknown;
                }
                _ => {}
            }
        }

        // Handle qualified associated types like `C::Item` where C is a generic parameter
        if type_path.path.segments.len() == 2 {
            let first_segment = &type_path.path.segments[0];
            let second_segment = &type_path.path.segments[1];
            let first_name = first_segment.ident.to_string();
            let second_name = second_segment.ident.to_string();

            // Check if the first segment is a generic parameter
            if let Some(id) = self.resolve_in_scope(&first_name) {
                if let Some(SymbolInfo::GenericParam { bounds, .. }) =
                    self.module.symbol_table.get(id)
                {
                    // Check if any bound has the associated type we're looking for
                    for bound in bounds {
                        if let ResolvedType::Named(named) = bound {
                            // Look up the trait to see if it has this associated type
                            if let Some(trait_id) = self.resolve_in_scope(&named.name) {
                                if let Some(SymbolInfo::Trait {
                                    associated_types, ..
                                }) = self.module.symbol_table.get(trait_id)
                                {
                                    if associated_types.contains(&second_name) {
                                        return ResolvedType::QualifiedAssociatedType {
                                            generic_name: first_name,
                                            assoc_type_name: second_name,
                                        };
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Get the last segment (the actual type name)
        let last_segment = type_path.path.segments.last().unwrap();
        let name = last_segment.ident.to_string();

        // Check for generic arguments
        let generic_args = self.extract_generic_args(&last_segment.arguments);

        // Handle well-known standard library generic types
        match name.as_str() {
            "Vec" | "VecDeque" | "LinkedList" | "BinaryHeap" => {
                return self.make_generic_type(&name, generic_args);
            }
            "Option" => {
                return self.make_generic_type("Option", generic_args);
            }
            "Result" => {
                return self.make_generic_type("Result", generic_args);
            }
            "Box" | "Rc" | "Arc" | "RefCell" | "Cell" | "Mutex" | "RwLock" | "PhantomData" => {
                return self.make_generic_type(&name, generic_args);
            }
            "HashMap" | "BTreeMap" => {
                return self.make_generic_type(&name, generic_args);
            }
            "HashSet" | "BTreeSet" => {
                return self.make_generic_type(&name, generic_args);
            }
            "Cow" => {
                return self.make_generic_type("Cow", generic_args);
            }
            _ => {}
        }

        // Resolve against symbol table
        if let Some(id) = self.resolve_in_scope(&name)
            && let Some(info) = self.module.symbol_table.get(id)
        {
            match info {
                SymbolInfo::Struct { name: struct_name, .. }
                | SymbolInfo::Enum { name: struct_name, .. }
                | SymbolInfo::Trait {
                    name: struct_name, ..
                } => {
                    let named_type = NamedType {
                        name: struct_name.clone(),
                        id,
                        token: self.module.id,
                    };

                    // If there are generic arguments, wrap in a GenericType
                    if !generic_args.is_empty() {
                        return ResolvedType::Generic(GenericType {
                            base: Box::new(named_type),
                            params: generic_args,
                        });
                    }

                    return ResolvedType::Named(named_type);
                }
                SymbolInfo::TypeAlias { target, .. } => {
                    // Return the target type of the alias
                    // If generic args are provided, we might need to substitute them (TODO)
                    // For now, just return the target.
                    return target.clone();
                }
                SymbolInfo::GenericParam { name: param_name, .. } => {
                    // Return a placeholder named type for generic params
                    return ResolvedType::Named(NamedType {
                        name: param_name.clone(),
                        id,
                        token: self.module.id,
                    });
                }
                _ => return ResolvedType::Unknown,
            }
        }

        // Query registry for external types (before falling back to placeholder)
        if self.registry.is_some() {
            // Build full path for lookup
            let full_path = type_path
                .path
                .segments
                .iter()
                .map(|s| s.ident.to_string())
                .collect::<Vec<_>>()
                .join("::");

            // Try full path first, then simple name
            if let Some(resolved) = self.resolve_from_registry(&full_path, generic_args.clone()) {
                return resolved;
            }
            if let Some(resolved) = self.resolve_from_registry(&name, generic_args.clone()) {
                return resolved;
            }
        }

        // If not in scope but has generic args, treat as an external generic type
        if !generic_args.is_empty() {
            return self.make_generic_type(&name, generic_args);
        }

        // Fallback: Assume it's a named type we missed or from stdlib (like Add, Copy, Debug)
        // Return a placeholder NamedType instead of Unknown to allow analysis to proceed
        ResolvedType::Named(NamedType {
            name: name.clone(),
            id: SymbolId::stdlib_placeholder(),
            token: self.module.id,
        })
    }

    /// Extract generic type arguments from path arguments
    pub(crate) fn extract_generic_args(
        &mut self,
        arguments: &syn::PathArguments,
    ) -> Vec<GenericParam<'id>> {
        match arguments {
            syn::PathArguments::AngleBracketed(args) => {
                args.args
                    .iter()
                    .filter_map(|arg| match arg {
                        syn::GenericArgument::Type(ty) => {
                            Some(GenericParam::Type(self.resolve_type(ty)))
                        }
                        syn::GenericArgument::Lifetime(lt) => {
                            Some(GenericParam::Lifetime(lt.ident.to_string()))
                        }
                        syn::GenericArgument::Const(expr) => {
                            // Try to parse const as a number
                            if let syn::Expr::Lit(syn::ExprLit {
                                lit: syn::Lit::Int(i),
                                ..
                            }) = expr
                            {
                                Some(GenericParam::Const(i.base10_parse().unwrap_or(0)))
                            } else {
                                None
                            }
                        }
                        _ => None,
                    })
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    /// Create a GenericType for well-known standard library types
    fn make_generic_type(
        &mut self,
        name: &str,
        params: Vec<GenericParam<'id>>,
    ) -> ResolvedType<'id> {
        let base = NamedType {
            name: name.to_string(),
            id: SymbolId::stdlib_placeholder(),
            token: self.module.id,
        };

        ResolvedType::Generic(GenericType {
            base: Box::new(base),
            params,
        })
    }

    /// Query registry and convert result to ResolvedType
    pub(crate) fn resolve_from_registry(
        &mut self,
        path: &str,
        generic_args: Vec<GenericParam<'id>>,
    ) -> Option<ResolvedType<'id>> {
        let registry = self.registry?;

        // Try full path lookup first
        let item = registry.get_by_path(path).or_else(|| {
            // Try simple name lookup
            registry.get_by_name(path).into_iter().next()
        })?;

        Some(self.convert_registry_item_to_type(item, generic_args))
    }

    /// Convert a registry item to ResolvedType
    fn convert_registry_item_to_type(
        &mut self,
        item: &RegistryItem,
        generic_args: Vec<GenericParam<'id>>,
    ) -> ResolvedType<'id> {
        match item {
            RegistryItem::Struct(s) => {
                let named = NamedType {
                    name: s.name.clone(),
                    id: SymbolId::stdlib_placeholder(),
                    token: self.module.id,
                };

                if generic_args.is_empty() {
                    ResolvedType::Named(named)
                } else {
                    ResolvedType::Generic(GenericType {
                        base: Box::new(named),
                        params: generic_args,
                    })
                }
            }
            RegistryItem::Enum(e) => {
                let named = NamedType {
                    name: e.name.clone(),
                    id: SymbolId::stdlib_placeholder(),
                    token: self.module.id,
                };

                if generic_args.is_empty() {
                    ResolvedType::Named(named)
                } else {
                    ResolvedType::Generic(GenericType {
                        base: Box::new(named),
                        params: generic_args,
                    })
                }
            }
            RegistryItem::Trait(t) => {
                let named = NamedType {
                    name: t.name.clone(),
                    id: SymbolId::stdlib_placeholder(),
                    token: self.module.id,
                };

                if generic_args.is_empty() {
                    ResolvedType::Named(named)
                } else {
                    ResolvedType::Generic(GenericType {
                        base: Box::new(named),
                        params: generic_args,
                    })
                }
            }
            RegistryItem::TypeAlias(ta) => {
                // Resolve to target type
                self.convert_type_ref_to_resolved(&ta.target)
            }
            _ => ResolvedType::Unknown,
        }
    }

    /// Convert TypeRef from registry to ResolvedType
    pub(crate) fn convert_type_ref_to_resolved(
        &mut self,
        type_ref: &RegistryTypeRef,
    ) -> ResolvedType<'id> {
        match type_ref {
            RegistryTypeRef::Primitive(p) => {
                ResolvedType::Primitive(match p {
                    PrimitiveTypeRef::Bool => PrimitiveType::Bool,
                    PrimitiveTypeRef::Char => PrimitiveType::Char,
                    PrimitiveTypeRef::Str => PrimitiveType::String,
                    // Number types (fit in JS number)
                    PrimitiveTypeRef::U8
                    | PrimitiveTypeRef::U16
                    | PrimitiveTypeRef::U32
                    | PrimitiveTypeRef::Usize
                    | PrimitiveTypeRef::I8
                    | PrimitiveTypeRef::I16
                    | PrimitiveTypeRef::I32
                    | PrimitiveTypeRef::Isize
                    | PrimitiveTypeRef::F32
                    | PrimitiveTypeRef::F64 => PrimitiveType::Number,
                    // BigInt types
                    PrimitiveTypeRef::U64
                    | PrimitiveTypeRef::U128
                    | PrimitiveTypeRef::I64
                    | PrimitiveTypeRef::I128 => PrimitiveType::BigInt,
                })
            }
            RegistryTypeRef::Named { path, args } => {
                let name = path.last().cloned().unwrap_or_default();
                let named = NamedType {
                    name,
                    id: SymbolId::stdlib_placeholder(),
                    token: self.module.id,
                };

                if args.is_empty() {
                    ResolvedType::Named(named)
                } else {
                    let converted_args: Vec<GenericParam<'id>> = args
                        .iter()
                        .map(|a| GenericParam::Type(self.convert_type_ref_to_resolved(a)))
                        .collect();
                    ResolvedType::Generic(GenericType {
                        base: Box::new(named),
                        params: converted_args,
                    })
                }
            }
            RegistryTypeRef::Generic(name) => {
                // Generic parameter - return as a named type placeholder
                ResolvedType::Named(NamedType {
                    name: name.clone(),
                    id: SymbolId::stdlib_placeholder(),
                    token: self.module.id,
                })
            }
            RegistryTypeRef::Tuple(types) => {
                ResolvedType::Tuple(
                    types
                        .iter()
                        .map(|t| self.convert_type_ref_to_resolved(t))
                        .collect(),
                )
            }
            RegistryTypeRef::Ref {
                inner, mutable, lifetime,
            } => ResolvedType::Reference(ReferenceType {
                element_type: Box::new(self.convert_type_ref_to_resolved(inner)),
                is_mutable: *mutable,
                lifetime: lifetime.clone(),
            }),
            RegistryTypeRef::Slice(inner) => {
                ResolvedType::Slice(Box::new(self.convert_type_ref_to_resolved(inner)))
            }
            RegistryTypeRef::Array { inner, len } => ResolvedType::Array {
                element_type: Box::new(self.convert_type_ref_to_resolved(inner)),
                length: *len,
            },
            RegistryTypeRef::Unit => ResolvedType::Unit,
            RegistryTypeRef::Never => ResolvedType::Never,
            _ => ResolvedType::Unknown,
        }
    }

    /// Convert a ResolvedName to a ResolvedType.
    ///
    /// This bridges the unified name resolution system with the type resolution system.
    /// - Symbol → looks up SymbolInfo and converts to appropriate ResolvedType
    /// - Type → returns the type directly
    /// - Module → returns Unknown (modules aren't types)
    pub(crate) fn resolved_name_to_type(
        &self,
        name: crate::semantic::ResolvedName<'id>,
        generic_args: Vec<GenericParam<'id>>,
    ) -> ResolvedType<'id> {
        use crate::semantic::ResolvedName;

        match name {
            ResolvedName::Symbol(sym) => {
                if let Some(info) = self.module.symbol_table.get(sym) {
                    match info {
                        SymbolInfo::Struct { name: struct_name, .. }
                        | SymbolInfo::Enum { name: struct_name, .. }
                        | SymbolInfo::Trait { name: struct_name, .. } => {
                            let named_type = NamedType {
                                name: struct_name.clone(),
                                id: sym,
                                token: self.module.id,
                            };

                            if generic_args.is_empty() {
                                ResolvedType::Named(named_type)
                            } else {
                                ResolvedType::Generic(GenericType {
                                    base: Box::new(named_type),
                                    params: generic_args,
                                })
                            }
                        }
                        SymbolInfo::TypeAlias { target, .. } => target.clone(),
                        SymbolInfo::GenericParam { name: param_name, .. } => {
                            ResolvedType::Named(NamedType {
                                name: param_name.clone(),
                                id: sym,
                                token: self.module.id,
                            })
                        }
                        _ => ResolvedType::Unknown,
                    }
                } else {
                    ResolvedType::Unknown
                }
            }
            ResolvedName::Type(ty) => {
                // If we have generic args and the type is Named, wrap in Generic
                if !generic_args.is_empty() {
                    if let ResolvedType::Named(named) = ty {
                        return ResolvedType::Generic(GenericType {
                            base: Box::new(named),
                            params: generic_args,
                        });
                    }
                }
                ty
            }
            ResolvedName::Module(_) => {
                // Modules aren't types
                ResolvedType::Unknown
            }
        }
    }

    /// Resolve a type path using the unified resolution chain.
    ///
    /// This method uses `resolve_path` for the path resolution and then
    /// converts the result to a ResolvedType.
    pub(crate) fn resolve_type_path_unified(
        &mut self,
        type_path: &syn::TypePath,
    ) -> Option<ResolvedType<'id>> {
        // Extract segments
        let segments: Vec<String> = type_path
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect();

        // Use unified resolution
        let resolved = self.resolve_path(&segments)?;

        // Extract generic arguments from the last segment
        let last_segment = type_path.path.segments.last()?;
        let generic_args = self.extract_generic_args(&last_segment.arguments);

        // Convert to ResolvedType
        Some(self.resolved_name_to_type(resolved, generic_args))
    }
}
