use crate::semantic::{
    GenericParam, GenericType, NamedType, PrimitiveType, ResolvedType, SemanticAnalyzer,
    SymbolInfo,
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
                    if let Some(self_type_name) = &self.current_self_type_name {
                        // Try to resolve the Self type to the actual named type
                        if let Some(id) = self
                            .current_scope
                            .resolve(self_type_name, &self.generic_context_stack)
                        {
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
            if let Some(id) = self
                .current_scope
                .resolve(&first_name, &self.generic_context_stack)
            {
                if let Some(SymbolInfo::GenericParam { bounds, .. }) =
                    self.module.symbol_table.get(id)
                {
                    // Check if any bound has the associated type we're looking for
                    for bound in bounds {
                        if let ResolvedType::Named(named) = bound {
                            // Look up the trait to see if it has this associated type
                            if let Some(trait_id) = self
                                .current_scope
                                .resolve(&named.name, &self.generic_context_stack)
                            {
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
        if let Some(id) = self.current_scope.resolve(&name, &self.generic_context_stack)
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

        // If not in scope but has generic args, treat as an external generic type
        if !generic_args.is_empty() {
            return self.make_generic_type(&name, generic_args);
        }

        // Fallback: Assume it's a named type we missed or from stdlib (like Add, Copy, Debug)
        // Return a placeholder NamedType instead of Unknown to allow analysis to proceed
        ResolvedType::Named(NamedType {
            name: name.clone(),
            id: crate::semantic::SymbolId::stdlib_placeholder(),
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
        use crate::semantic::SymbolId;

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
}
