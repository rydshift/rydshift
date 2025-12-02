//! # Semantic Analyzer: Function Call Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Call` variants.
mod method;

use crate::semantic::{
    EnumVariant, EnumVariantKind, GenericType, NamedType, ResolvedExpression,
    ResolvedExpressionKind, ResolvedType, SemanticAnalyzer, SymbolId, SymbolInfo,
};
use crate::semantic::types::GenericParam;
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes a function call expression (`my_func(a, b)`).
    ///
    /// This function handles:
    /// - Regular function calls
    /// - Tuple struct construction (e.g., `Cents(100)`)
    /// - Enum variant construction (e.g., `Some(value)`, `Message::Move { x, y }`)
    /// - Standard library type constructors (e.g., `Vec::new()`, `String::from()`)
    pub(super) fn analyze_expr_call(
        &mut self,
        expr: &syn::ExprCall,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        self.analyze_expr_call_with_expected(expr, None)
    }

    /// Analyzes a function call expression with optional expected type hint.
    /// This enables bidirectional type inference for function arguments.
    pub(super) fn analyze_expr_call_with_expected(
        &mut self,
        expr: &syn::ExprCall,
        expected: Option<&ResolvedType<'id>>,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        // First, check if this is a path expression (most common case)
        if let syn::Expr::Path(path_expr) = &*expr.func {
            let path = &path_expr.path;

            // Check for std library type constructors BEFORE analyzing args
            // so we can pass expected types to the arguments
            if path.segments.len() == 2 {
                let type_name = path.segments[0].ident.to_string();
                let method_name = path.segments[1].ident.to_string();

                // Extract turbofish type arguments if present (e.g., HashMap::<K, V>::new())
                let turbofish_args = self.extract_generic_args(&path.segments[0].arguments);

                // Determine expected argument types based on expected return type
                let expected_arg_type = self.infer_constructor_arg_type(&type_name, &method_name, expected);

                // Analyze arguments with expected type hint
                let args: Vec<ResolvedExpression<'id>> = expr
                    .args
                    .iter()
                    .map(|arg| self.analyze_expr_with_expected(arg, expected_arg_type.as_ref()))
                    .collect();

                // Check if this is a standard library type constructor
                if let Some((kind, ty)) =
                    self.try_std_type_constructor_with_expected(&type_name, &method_name, args.clone(), turbofish_args, expected)
                {
                    return (kind, ty);
                }

                // Check if this is an enum variant with arguments (e.g., Option::Some(value))
                if let Some(enum_id) = self
                    .current_scope
                    .resolve(&type_name, &self.generic_context_stack)
                {
                    if let Some(SymbolInfo::Enum {
                        name: enum_name,
                        variants,
                        ..
                    }) = self.module.symbol_table.get(enum_id)
                    {
                        if let Some(variant) = variants.get(&method_name) {
                            let variant_kind = match variant {
                                EnumVariant::Unit => EnumVariantKind::Unit,
                                EnumVariant::Tuple(_) => EnumVariantKind::Tuple(args),
                                EnumVariant::Struct(_) => {
                                    // This shouldn't happen for call syntax
                                    EnumVariantKind::Unit
                                }
                            };

                            let ty = ResolvedType::Named(NamedType {
                                name: enum_name.clone(),
                                id: enum_id,
                                token: self.module.id,
                            });

                            return (
                                ResolvedExpressionKind::EnumVariantLiteral {
                                    enum_id,
                                    enum_name: enum_name.clone(),
                                    variant_name: method_name,
                                    variant_kind,
                                },
                                ty,
                            );
                        }
                    }
                }
            }

            // Single-segment path: could be a tuple struct, regular function, or prelude enum variant
            if path.segments.len() == 1 {
                let name = path.segments[0].ident.to_string();

                // Analyze arguments (without expected type hint for these cases)
                let args: Vec<ResolvedExpression<'id>> =
                    expr.args.iter().map(|arg| self.analyze_expr(arg)).collect();

                // Check for well-known prelude enum variants (Some, None, Ok, Err)
                if let Some((kind, ty)) = self.try_prelude_enum_variant(&name, args.clone()) {
                    return (kind, ty);
                }

                // Try to resolve as a type in scope (tuple struct or enum variant)
                if let Some(id) = self
                    .current_scope
                    .resolve(&name, &self.generic_context_stack)
                {
                    // Clone the symbol info to avoid borrow conflicts
                    let symbol_info = self.module.symbol_table.get(id).cloned();
                    match symbol_info {
                        Some(SymbolInfo::Struct {
                            name: struct_name,
                            fields,
                            generics,
                            ..
                        }) => {
                            // Check if this is a tuple struct (fields have numeric names like "0", "1")
                            let is_tuple_struct = !fields.is_empty()
                                && fields
                                    .first()
                                    .is_some_and(|(name, _)| name.parse::<usize>().is_ok());

                            if is_tuple_struct {
                                // Build the resolved type, handling generics if present
                                let ty = if generics.is_empty() {
                                    ResolvedType::Named(NamedType {
                                        name: struct_name.clone(),
                                        id,
                                        token: self.module.id,
                                    })
                                } else {
                                    // Infer generic type parameters from field values
                                    // For tuple structs, we need to extract the inner type
                                    // e.g., Boxed<T>(Box<T>) with arg Box<Cents> -> T = Cents
                                    let type_params: Vec<GenericParam<'id>> = generics
                                        .iter()
                                        .enumerate()
                                        .map(|(i, g)| {
                                            // Try to infer from field types
                                            // Match the field position with the generic parameter
                                            if let Some(arg) = args.get(i) {
                                                // For tuple structs, extract the inner type if wrapped
                                                // e.g., Box<Cents> -> Cents for Boxed<T>(Box<T>)
                                                let inferred = self.extract_element_type(&arg.resolved_type);
                                                GenericParam::Type(inferred)
                                            } else if !g.bounds.is_empty() {
                                                // If we have bounds, try first bound as fallback
                                                GenericParam::Type(g.bounds.first().cloned().unwrap_or(ResolvedType::Unknown))
                                            } else {
                                                GenericParam::Type(ResolvedType::Unknown)
                                            }
                                        })
                                        .collect();

                                    ResolvedType::Generic(GenericType {
                                        base: Box::new(NamedType {
                                            name: struct_name.clone(),
                                            id,
                                            token: self.module.id,
                                        }),
                                        params: type_params,
                                    })
                                };

                                return (
                                    ResolvedExpressionKind::TupleStructLiteral {
                                        struct_id: id,
                                        struct_name: struct_name.clone(),
                                        fields: args,
                                    },
                                    ty,
                                );
                            }
                        }
                        Some(SymbolInfo::Enum {
                            name: enum_name,
                            variants,
                            ..
                        }) => {
                            // Check if this is a unit enum variant being called (shouldn't have args)
                            // This handles cases like `None` used in a call context (rare but possible)
                            if let Some(variant) = variants.get(&name) {
                                let variant_kind = match variant {
                                    EnumVariant::Unit => EnumVariantKind::Unit,
                                    EnumVariant::Tuple(_) => EnumVariantKind::Tuple(args.clone()),
                                    EnumVariant::Struct(_) => EnumVariantKind::Unit,
                                };

                                let ty = ResolvedType::Named(NamedType {
                                    name: enum_name.clone(),
                                    id,
                                    token: self.module.id,
                                });

                                return (
                                    ResolvedExpressionKind::EnumVariantLiteral {
                                        enum_id: id,
                                        enum_name: enum_name.clone(),
                                        variant_name: name,
                                        variant_kind,
                                    },
                                    ty,
                                );
                            }
                        }
                        Some(SymbolInfo::Function { signature, .. }) => {
                            // Regular function call
                            let type_args = self.extract_type_args_from_path(path);
                            let return_type = (*signature.return_type).clone();

                            return (
                                ResolvedExpressionKind::FunctionCall {
                                    function_id: id,
                                    args,
                                    type_args,
                                },
                                return_type,
                            );
                        }
                        _ => {}
                    }
                }
            }
        }

        // Fallback: analyze as a regular function call
        let callee_expr = self.analyze_expr(&expr.func);

        let (function_id, function_type) = match &callee_expr.kind {
            ResolvedExpressionKind::Variable(id) => {
                if let Some(SymbolInfo::Function { signature, .. }) =
                    self.module.symbol_table.get(*id)
                {
                    (*id, signature.clone())
                } else {
                    eprintln!("Error: Called object is not a function.");
                    return (
                        ResolvedExpressionKind::Literal(crate::semantic::ResolvedLiteral::Unit),
                        ResolvedType::Unknown,
                    );
                }
            }
            _ => {
                eprintln!(
                    "Error: Calling complex expressions (like closures) is not yet supported."
                );
                return (
                    ResolvedExpressionKind::Literal(crate::semantic::ResolvedLiteral::Unit),
                    ResolvedType::Unknown,
                );
            }
        };

        let args: Vec<ResolvedExpression<'id>> =
            expr.args.iter().map(|arg| self.analyze_expr(arg)).collect();

        let type_args = if let syn::Expr::Path(p) = &*expr.func {
            self.extract_type_args_from_path(&p.path)
        } else {
            vec![]
        };

        let kind = ResolvedExpressionKind::FunctionCall {
            function_id,
            args,
            type_args,
        };

        let return_type = *function_type.return_type;

        (kind, return_type)
    }

    /// Extract type arguments from a path (e.g., `collect::<Vec<_>>()`)
    fn extract_type_args_from_path(&mut self, path: &syn::Path) -> Vec<ResolvedType<'id>> {
        path.segments
            .last()
            .map_or(vec![], |segment| match &segment.arguments {
                syn::PathArguments::AngleBracketed(angle_args) => angle_args
                    .args
                    .iter()
                    .filter_map(|arg| match arg {
                        syn::GenericArgument::Type(ty) => Some(self.resolve_type(ty)),
                        _ => None,
                    })
                    .collect(),
                _ => vec![],
            })
    }

    /// Try to handle prelude enum variants (Some, None, Ok, Err)
    fn try_prelude_enum_variant(
        &self,
        name: &str,
        args: Vec<ResolvedExpression<'id>>,
    ) -> Option<(ResolvedExpressionKind<'id>, ResolvedType<'id>)> {
        use crate::semantic::{GenericParam, GenericType, SymbolId};

        match name {
            "Some" => {
                // Some(value) - infer type from the argument
                let inner_type = args
                    .first()
                    .map(|arg| arg.resolved_type.clone())
                    .unwrap_or(ResolvedType::Unknown);

                let option_type = ResolvedType::Generic(GenericType {
                    base: Box::new(NamedType {
                        name: "Option".to_string(),
                        id: SymbolId::stdlib_placeholder(),
                        token: self.module.id,
                    }),
                    params: vec![GenericParam::Type(inner_type)],
                });

                Some((
                    ResolvedExpressionKind::PreludeEnumVariant {
                        enum_name: "Option".to_string(),
                        variant_name: "Some".to_string(),
                        args,
                    },
                    option_type,
                ))
            }
            "None" => {
                let option_type = ResolvedType::Generic(GenericType {
                    base: Box::new(NamedType {
                        name: "Option".to_string(),
                        id: SymbolId::stdlib_placeholder(),
                        token: self.module.id,
                    }),
                    params: vec![GenericParam::Type(ResolvedType::Unknown)],
                });

                Some((
                    ResolvedExpressionKind::PreludeEnumVariant {
                        enum_name: "Option".to_string(),
                        variant_name: "None".to_string(),
                        args: vec![],
                    },
                    option_type,
                ))
            }
            "Ok" => {
                // Ok(value) - infer type from the argument
                let inner_type = args
                    .first()
                    .map(|arg| arg.resolved_type.clone())
                    .unwrap_or(ResolvedType::Unknown);

                let result_type = ResolvedType::Generic(GenericType {
                    base: Box::new(NamedType {
                        name: "Result".to_string(),
                        id: SymbolId::stdlib_placeholder(),
                        token: self.module.id,
                    }),
                    params: vec![
                        GenericParam::Type(inner_type),
                        GenericParam::Type(ResolvedType::Unknown),
                    ],
                });

                Some((
                    ResolvedExpressionKind::PreludeEnumVariant {
                        enum_name: "Result".to_string(),
                        variant_name: "Ok".to_string(),
                        args,
                    },
                    result_type,
                ))
            }
            "Err" => {
                // Err(error) - infer type from the argument
                let inner_type = args
                    .first()
                    .map(|arg| arg.resolved_type.clone())
                    .unwrap_or(ResolvedType::Unknown);

                let result_type = ResolvedType::Generic(GenericType {
                    base: Box::new(NamedType {
                        name: "Result".to_string(),
                        id: SymbolId::stdlib_placeholder(),
                        token: self.module.id,
                    }),
                    params: vec![
                        GenericParam::Type(ResolvedType::Unknown),
                        GenericParam::Type(inner_type),
                    ],
                });

                Some((
                    ResolvedExpressionKind::PreludeEnumVariant {
                        enum_name: "Result".to_string(),
                        variant_name: "Err".to_string(),
                        args,
                    },
                    result_type,
                ))
            }
            _ => None,
        }
    }

    /// Try to handle standard library type constructors
    fn try_std_type_constructor(
        &self,
        type_name: &str,
        method_name: &str,
        args: Vec<ResolvedExpression<'id>>,
        turbofish_args: Vec<GenericParam<'id>>,
    ) -> Option<(ResolvedExpressionKind<'id>, ResolvedType<'id>)> {
        // Check if this is a known std library type constructor
        let is_std_type = matches!(
            type_name,
            "Vec"
                | "String"
                | "HashMap"
                | "HashSet"
                | "BTreeMap"
                | "BTreeSet"
                | "VecDeque"
                | "LinkedList"
                | "BinaryHeap"
                | "Box"
                | "Rc"
                | "Arc"
                | "RefCell"
                | "Cell"
                | "Mutex"
                | "RwLock"
                | "Instant"
                | "SystemTime"
                | "Duration"
                | "PhantomData"
                // Primitives
                | "i8" | "i16" | "i32" | "i64" | "i128" | "isize"
                | "u8" | "u16" | "u32" | "u64" | "u128" | "usize"
                | "f32" | "f64" | "bool" | "char"
        );

        let is_constructor = matches!(
            method_name,
            "new" | "from" | "with_capacity" | "default" | "from_iter" | "now" | "UNIX_EPOCH"
        );

        if is_std_type && is_constructor {
            let return_type = match type_name {
                "i64" | "u64" | "i128" | "u128" => {
                    ResolvedType::Primitive(crate::semantic::PrimitiveType::BigInt)
                }
                "i8" | "i16" | "i32" | "u8" | "u16" | "u32" | "usize" | "isize" | "f32" | "f64" => {
                    ResolvedType::Primitive(crate::semantic::PrimitiveType::Number)
                }
                "bool" => ResolvedType::Primitive(crate::semantic::PrimitiveType::Bool),
                "char" => ResolvedType::Primitive(crate::semantic::PrimitiveType::Char),
                "String" => ResolvedType::Primitive(crate::semantic::PrimitiveType::String),
                // Collection types - use turbofish args if present, otherwise infer from arguments
                "HashMap" | "BTreeMap" => {
                    let params = if !turbofish_args.is_empty() {
                        turbofish_args
                    } else if method_name == "from" && !args.is_empty() {
                        // Try to infer K, V types from HashMap::from([...]) array argument
                        // The array should contain tuples like [(k1, v1), (k2, v2), ...]
                        self.infer_map_types_from_array(&args[0])
                            .unwrap_or_else(|| vec![
                                GenericParam::Type(ResolvedType::Unknown),
                                GenericParam::Type(ResolvedType::Unknown),
                            ])
                    } else {
                        // Use Unknown params - will be inferred from .insert() calls
                        vec![
                            GenericParam::Type(ResolvedType::Unknown),
                            GenericParam::Type(ResolvedType::Unknown),
                        ]
                    };
                    ResolvedType::Generic(GenericType {
                        base: Box::new(NamedType {
                            name: type_name.to_string(),
                            id: SymbolId::stdlib_placeholder(),
                            token: self.module.id,
                        }),
                        params,
                    })
                }
                "HashSet" | "BTreeSet" => {
                    let params = if !turbofish_args.is_empty() {
                        turbofish_args
                    } else {
                        // Use Unknown param - will be inferred from .insert() calls
                        vec![GenericParam::Type(ResolvedType::Unknown)]
                    };
                    ResolvedType::Generic(GenericType {
                        base: Box::new(NamedType {
                            name: type_name.to_string(),
                            id: SymbolId::stdlib_placeholder(),
                            token: self.module.id,
                        }),
                        params,
                    })
                }
                "Vec" | "VecDeque" | "LinkedList" | "BinaryHeap" => {
                    let params = if !turbofish_args.is_empty() {
                        turbofish_args
                    } else {
                        // Use Unknown param - will be inferred from .push() calls
                        vec![GenericParam::Type(ResolvedType::Unknown)]
                    };
                    ResolvedType::Generic(GenericType {
                        base: Box::new(NamedType {
                            name: type_name.to_string(),
                            id: SymbolId::stdlib_placeholder(),
                            token: self.module.id,
                        }),
                        params,
                    })
                }
                // Smart pointer constructors: Box::new(value), Rc::new(value), Arc::new(value)
                // Infer the inner type from the argument
                "Box" | "Rc" | "Arc" | "RefCell" | "Cell" | "Mutex" | "RwLock" => {
                    let params = if !turbofish_args.is_empty() {
                        turbofish_args
                    } else if method_name == "new" && !args.is_empty() {
                        // Infer inner type from the argument
                        vec![GenericParam::Type(args[0].resolved_type.clone())]
                    } else {
                        vec![GenericParam::Type(ResolvedType::Unknown)]
                    };
                    ResolvedType::Generic(GenericType {
                        base: Box::new(NamedType {
                            name: type_name.to_string(),
                            id: SymbolId::stdlib_placeholder(),
                            token: self.module.id,
                        }),
                        params,
                    })
                }
                _ => ResolvedType::Unknown,
            };

            Some((
                ResolvedExpressionKind::StdTypeConstructor {
                    type_name: type_name.to_string(),
                    method_name: method_name.to_string(),
                    args,
                },
                return_type,
            ))
        } else {
            None
        }
    }

    /// Extract the inner element type from a container type.
    /// For example: Vec<i32> -> i32, Box<String> -> String, [[T; C]; R] -> T
    fn extract_element_type(&self, ty: &ResolvedType<'id>) -> ResolvedType<'id> {
        match ty {
            ResolvedType::Generic(generic_ty) => {
                // For generic types, extract the first type parameter
                generic_ty
                    .params
                    .iter()
                    .find_map(|p| {
                        if let GenericParam::Type(inner) = p {
                            Some(self.extract_element_type(inner))
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| ty.clone())
            }
            ResolvedType::Slice(elem) | ResolvedType::Reference(crate::semantic::ReferenceType { element_type: elem, .. }) => {
                self.extract_element_type(elem)
            }
            ResolvedType::Array { element_type, .. } => {
                self.extract_element_type(element_type)
            }
            _ => ty.clone(),
        }
    }

    /// Infer Map<K, V> type parameters from an array literal argument.
    /// For HashMap::from([("a", 1), ("b", 2)]), extract K=String, V=Number from the first tuple.
    fn infer_map_types_from_array(&self, arg: &ResolvedExpression<'id>) -> Option<Vec<GenericParam<'id>>> {
        // Check if the argument is an array type with tuple elements
        match &arg.resolved_type {
            ResolvedType::Array { element_type, .. } => {
                // Element type should be a tuple (K, V)
                if let ResolvedType::Tuple(tuple_elems) = element_type.as_ref() {
                    if tuple_elems.len() == 2 {
                        return Some(vec![
                            GenericParam::Type(tuple_elems[0].clone()),
                            GenericParam::Type(tuple_elems[1].clone()),
                        ]);
                    }
                }
            }
            ResolvedType::Slice(element_type) => {
                // Element type should be a tuple (K, V)
                if let ResolvedType::Tuple(tuple_elems) = element_type.as_ref() {
                    if tuple_elems.len() == 2 {
                        return Some(vec![
                            GenericParam::Type(tuple_elems[0].clone()),
                            GenericParam::Type(tuple_elems[1].clone()),
                        ]);
                    }
                }
            }
            _ => {}
        }

        // Also check if the expression itself is an ArrayLiteral
        if let ResolvedExpressionKind::ArrayLiteral(elements) = &arg.kind {
            if let Some(first_elem) = elements.first() {
                // Check if it's a tuple
                if let ResolvedType::Tuple(tuple_elems) = &first_elem.resolved_type {
                    if tuple_elems.len() == 2 {
                        return Some(vec![
                            GenericParam::Type(tuple_elems[0].clone()),
                            GenericParam::Type(tuple_elems[1].clone()),
                        ]);
                    }
                }
            }
        }

        None
    }

    /// Infer the expected argument type for a constructor based on the expected return type.
    /// For example, BTreeMap::from(array) with expected BTreeMap<String, String>
    /// should expect the array to have elements of type (String, String).
    fn infer_constructor_arg_type(
        &self,
        type_name: &str,
        method_name: &str,
        expected: Option<&ResolvedType<'id>>,
    ) -> Option<ResolvedType<'id>> {
        let expected = expected?;

        // For Map::from(array), expect array of (K, V) tuples
        if matches!(type_name, "HashMap" | "BTreeMap") && method_name == "from" {
            if let ResolvedType::Generic(g) = expected {
                if g.params.len() >= 2 {
                    if let (Some(GenericParam::Type(k)), Some(GenericParam::Type(v))) =
                        (g.params.get(0), g.params.get(1))
                    {
                        // Expected array element type is (K, V)
                        return Some(ResolvedType::Array {
                            element_type: Box::new(ResolvedType::Tuple(vec![k.clone(), v.clone()])),
                            length: 0, // Length is unknown at this point
                        });
                    }
                }
            }
        }

        // For Set::from(array), expect array of T
        if matches!(type_name, "HashSet" | "BTreeSet") && method_name == "from" {
            if let ResolvedType::Generic(g) = expected {
                if let Some(GenericParam::Type(elem_type)) = g.params.first() {
                    return Some(ResolvedType::Array {
                        element_type: Box::new(elem_type.clone()),
                        length: 0,
                    });
                }
            }
        }

        None
    }

    /// Try to handle standard library type constructors with expected type hint.
    fn try_std_type_constructor_with_expected(
        &self,
        type_name: &str,
        method_name: &str,
        args: Vec<ResolvedExpression<'id>>,
        turbofish_args: Vec<GenericParam<'id>>,
        expected: Option<&ResolvedType<'id>>,
    ) -> Option<(ResolvedExpressionKind<'id>, ResolvedType<'id>)> {
        // Check if this is a known std library type constructor
        let is_std_type = matches!(
            type_name,
            "Vec"
                | "String"
                | "HashMap"
                | "HashSet"
                | "BTreeMap"
                | "BTreeSet"
                | "VecDeque"
                | "LinkedList"
                | "BinaryHeap"
                | "Box"
                | "Rc"
                | "Arc"
                | "RefCell"
                | "Cell"
                | "Mutex"
                | "RwLock"
                | "Instant"
                | "SystemTime"
                | "Duration"
                | "PhantomData"
                // Primitives
                | "i8" | "i16" | "i32" | "i64" | "i128" | "isize"
                | "u8" | "u16" | "u32" | "u64" | "u128" | "usize"
                | "f32" | "f64" | "bool" | "char"
        );

        let is_constructor = matches!(
            method_name,
            "new" | "from" | "with_capacity" | "default" | "from_iter" | "now" | "UNIX_EPOCH"
        );

        if is_std_type && is_constructor {
            let return_type = match type_name {
                "i64" | "u64" | "i128" | "u128" => {
                    ResolvedType::Primitive(crate::semantic::PrimitiveType::BigInt)
                }
                "i8" | "i16" | "i32" | "u8" | "u16" | "u32" | "usize" | "isize" | "f32" | "f64" => {
                    ResolvedType::Primitive(crate::semantic::PrimitiveType::Number)
                }
                "bool" => ResolvedType::Primitive(crate::semantic::PrimitiveType::Bool),
                "char" => ResolvedType::Primitive(crate::semantic::PrimitiveType::Char),
                "String" => ResolvedType::Primitive(crate::semantic::PrimitiveType::String),
                // Collection types - use expected type, turbofish, or infer from arguments
                "HashMap" | "BTreeMap" => {
                    // Priority: turbofish > expected > inferred from args
                    let params = if !turbofish_args.is_empty() {
                        turbofish_args
                    } else if let Some(ResolvedType::Generic(g)) = expected {
                        // Use expected type parameters if available
                        g.params.clone()
                    } else if method_name == "from" && !args.is_empty() {
                        self.infer_map_types_from_array(&args[0])
                            .unwrap_or_else(|| vec![
                                GenericParam::Type(ResolvedType::Unknown),
                                GenericParam::Type(ResolvedType::Unknown),
                            ])
                    } else {
                        vec![
                            GenericParam::Type(ResolvedType::Unknown),
                            GenericParam::Type(ResolvedType::Unknown),
                        ]
                    };
                    ResolvedType::Generic(GenericType {
                        base: Box::new(NamedType {
                            name: type_name.to_string(),
                            id: SymbolId::stdlib_placeholder(),
                            token: self.module.id,
                        }),
                        params,
                    })
                }
                "HashSet" | "BTreeSet" => {
                    let params = if !turbofish_args.is_empty() {
                        turbofish_args
                    } else if let Some(ResolvedType::Generic(g)) = expected {
                        g.params.clone()
                    } else {
                        vec![GenericParam::Type(ResolvedType::Unknown)]
                    };
                    ResolvedType::Generic(GenericType {
                        base: Box::new(NamedType {
                            name: type_name.to_string(),
                            id: SymbolId::stdlib_placeholder(),
                            token: self.module.id,
                        }),
                        params,
                    })
                }
                "Vec" | "VecDeque" | "LinkedList" | "BinaryHeap" => {
                    let params = if !turbofish_args.is_empty() {
                        turbofish_args
                    } else if let Some(ResolvedType::Generic(g)) = expected {
                        g.params.clone()
                    } else {
                        vec![GenericParam::Type(ResolvedType::Unknown)]
                    };
                    ResolvedType::Generic(GenericType {
                        base: Box::new(NamedType {
                            name: type_name.to_string(),
                            id: SymbolId::stdlib_placeholder(),
                            token: self.module.id,
                        }),
                        params,
                    })
                }
                // Smart pointer constructors
                "Box" | "Rc" | "Arc" | "RefCell" | "Cell" | "Mutex" | "RwLock" => {
                    let params = if !turbofish_args.is_empty() {
                        turbofish_args
                    } else if method_name == "new" && !args.is_empty() {
                        vec![GenericParam::Type(args[0].resolved_type.clone())]
                    } else {
                        vec![GenericParam::Type(ResolvedType::Unknown)]
                    };
                    ResolvedType::Generic(GenericType {
                        base: Box::new(NamedType {
                            name: type_name.to_string(),
                            id: SymbolId::stdlib_placeholder(),
                            token: self.module.id,
                        }),
                        params,
                    })
                }
                _ => ResolvedType::Unknown,
            };

            Some((
                ResolvedExpressionKind::StdTypeConstructor {
                    type_name: type_name.to_string(),
                    method_name: method_name.to_string(),
                    args,
                },
                return_type,
            ))
        } else {
            None
        }
    }
}
