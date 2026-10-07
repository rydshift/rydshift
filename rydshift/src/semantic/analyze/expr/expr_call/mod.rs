//! # Semantic Analyzer: Function Call Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::Call` variants.
mod method;

use crate::registry::{
    EnumVariant, GenericParam, GenericType, NamedType, PrimitiveType, ResolvedType,
    SemanticAnalyzer, SymbolId, SymbolInfo,
};
use crate::semantic::{EnumVariantKind, ResolvedExpression, ResolvedExpressionKind};
use syn;

impl<'a> SemanticAnalyzer<'a> {
    /// Analyzes a function call expression (`my_func(a, b)`).
    ///
    /// This function handles:
    /// - Regular function calls
    /// - Tuple struct construction (e.g., `Cents(100)`)
    /// - Enum variant construction (e.g., `Some(value)`, `Message::Move { x, y }`)
    /// - Standard library type constructors (e.g., `Vec::new()`, `String::from()`)
    /// - Expanded macro forms (e.g., `::std::io::_print(format_args!(...))`)
    pub(super) fn analyze_expr_call_with_expected(
        &mut self,
        expr: &syn::ExprCall,
        expected: Option<&ResolvedType>,
    ) -> (ResolvedExpressionKind, ResolvedType) {
        // First, check for expanded macro forms (println!, format!, etc.)
        if let Some(result) = self.try_expanded_macro_form(expr) {
            return result;
        }

        // Next, check if this is a path expression (most common case)
        if let syn::Expr::Path(path_expr) = &*expr.func {
            let path = &path_expr.path;

            // Check for web API calls (document::, window::, console::, etc.)
            // These should be transpiled to direct JavaScript global calls
            if path.segments.len() == 2 {
                let first_segment = path.segments[0].ident.to_string();

                // Check if this is a known web API global
                if let Some((global_name, return_type)) =
                    Self::try_web_api_global(&first_segment, &path.segments[1].ident.to_string())
                {
                    let method_name = path.segments[1].ident.to_string();
                    let args: Vec<ResolvedExpression> =
                        expr.args.iter().map(|arg| self.analyze_expr(arg)).collect();

                    return (
                        ResolvedExpressionKind::WebApiCall {
                            global_name,
                            method_name,
                            args,
                        },
                        return_type,
                    );
                }
            }

            // Check for std library type constructors BEFORE analyzing args
            // so we can pass expected types to the arguments
            if path.segments.len() == 2 {
                let type_name = path.segments[0].ident.to_string();
                let method_name = path.segments[1].ident.to_string();

                // Extract turbofish type arguments if present (e.g., HashMap::<K, V>::new())
                let turbofish_args = self.extract_generic_args(&path.segments[0].arguments);

                // Determine expected argument types based on expected return type
                let expected_arg_type =
                    self.infer_constructor_arg_type(&type_name, &method_name, expected);

                // Analyze arguments with expected type hint
                let args: Vec<ResolvedExpression> = expr
                    .args
                    .iter()
                    .map(|arg| self.analyze_expr_with_expected(arg, expected_arg_type.as_ref()))
                    .collect();

                // Check if this is a standard library type constructor
                if let Some((kind, ty)) = self.try_std_type_constructor_with_expected(
                    &type_name,
                    &method_name,
                    args.clone(),
                    turbofish_args,
                    expected,
                ) {
                    return (kind, ty);
                }

                // Check if this is an enum variant with arguments (e.g., Option::Some(value))
                if let Some(enum_id) = self.resolve_in_scope(&type_name)
                    && let Some(SymbolInfo::Enum {
                        name: enum_name,
                        variants,
                        ..
                    }) = self.module().symbol_table.get(enum_id)
                    && let Some(variant) = variants.get(&method_name)
                {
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
                        module: self.module().id,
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

                // Check if this is a user-defined struct impl method (e.g., Point::new)
                if let Some(struct_id) = self.resolve_in_scope(&type_name)
                    && let Some(SymbolInfo::Struct { .. }) =
                        self.module().symbol_table.get(struct_id)
                {
                    // Look for a function with this name that belongs to this type
                    if let Some(func_id) = self.find_impl_method(&type_name, &method_name) {
                        // Clone the return type before any mutable borrows
                        let return_type =
                            self.module()
                                .symbol_table
                                .get(func_id)
                                .and_then(|info| match info {
                                    SymbolInfo::Function { signature, .. } => {
                                        Some((*signature.return_type).clone())
                                    }
                                    _ => None,
                                });

                        if let Some(return_type) = return_type {
                            let type_args = self.extract_type_args_from_path(path);

                            return (
                                ResolvedExpressionKind::FunctionCall {
                                    function_id: func_id,
                                    args,
                                    type_args,
                                },
                                return_type,
                            );
                        }
                    }
                }
            }

            // Single-segment path: could be a tuple struct, regular function, or prelude enum variant
            if path.segments.len() == 1 {
                let name = path.segments[0].ident.to_string();

                // Analyze arguments (without expected type hint for these cases)
                let args: Vec<ResolvedExpression> =
                    expr.args.iter().map(|arg| self.analyze_expr(arg)).collect();

                // Check for well-known prelude enum variants (Some, None, Ok, Err)
                // Use expected type or function return type to infer missing generic params
                let expected_for_prelude =
                    expected.or_else(|| self.fn_stack.last().map(|f| &f.return_type));
                if let Some((kind, ty)) =
                    self.try_prelude_enum_variant(&name, args.clone(), expected_for_prelude)
                {
                    return (kind, ty);
                }

                // Try to resolve as a type in scope (tuple struct or enum variant)
                if let Some(id) = self.resolve_in_scope(&name) {
                    // Clone the symbol info to avoid borrow conflicts
                    let symbol_info = self.module().symbol_table.get(id).cloned();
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
                                        module: self.module().id,
                                    })
                                } else {
                                    // Infer generic type parameters from field values
                                    // For tuple structs, we need to extract the inner type
                                    // e.g., Boxed<T>(Box<T>) with arg Box<Cents> -> T = Cents
                                    let type_params: Vec<GenericParam> = generics
                                        .iter()
                                        .enumerate()
                                        .map(|(i, g)| {
                                            // Try to infer from field types
                                            // Match the field position with the generic parameter
                                            if let Some(arg) = args.get(i) {
                                                // For tuple structs, extract the inner type if wrapped
                                                // e.g., Box<Cents> -> Cents for Boxed<T>(Box<T>)
                                                let inferred =
                                                    Self::extract_element_type(&arg.resolved_type);
                                                GenericParam::Type(inferred)
                                            } else if !g.bounds.is_empty() {
                                                // If we have bounds, try first bound as fallback
                                                GenericParam::Type(
                                                    g.bounds
                                                        .first()
                                                        .cloned()
                                                        .unwrap_or(ResolvedType::Unknown),
                                                )
                                            } else {
                                                GenericParam::Type(ResolvedType::Unknown)
                                            }
                                        })
                                        .collect();

                                    ResolvedType::Generic(GenericType {
                                        base: Box::new(NamedType {
                                            name: struct_name.clone(),
                                            id,
                                            module: self.module().id,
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
                                    module: self.module().id,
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

            // Check for multi-segment paths that could be stdlib/external functions
            // (e.g., std::mem::drop, std::cmp::max, std::io::stdin)
            if path.segments.len() >= 2 {
                let full_path: String = path
                    .segments
                    .iter()
                    .map(|s| s.ident.to_string())
                    .collect::<Vec<_>>()
                    .join("::");

                // Try database lookup for standalone functions
                if let Some(SymbolInfo::Function { signature, .. }) =
                    self.resolve_from_db_by_path(&full_path)
                {
                    let args: Vec<ResolvedExpression> =
                        expr.args.iter().map(|arg| self.analyze_expr(arg)).collect();

                    let return_type = *signature.return_type;

                    return (
                        ResolvedExpressionKind::StdFunctionCall {
                            path: full_path,
                            args,
                        },
                        return_type,
                    );
                }
            }
        }

        // Fallback: analyze as a regular function call
        let callee_expr = self.analyze_expr(&expr.func);
        let args: Vec<ResolvedExpression> =
            expr.args.iter().map(|arg| self.analyze_expr(arg)).collect();

        // Fast path: identifier callees that resolve to a known SymbolId.
        // We keep emitting `FunctionCall { function_id, .. }` for these so
        // existing codegen / lookups continue to work unchanged.
        if let ResolvedExpressionKind::Variable(id) = &callee_expr.kind
            && let Some(info) = self.module().symbol_table.get(*id)
        {
            if !info.is_callable() {
                let symbol_name = info.name().unwrap_or("<unknown>");
                eprintln!("Error: `{}` is not callable.", symbol_name);
                return (
                    ResolvedExpressionKind::Literal(crate::semantic::ResolvedLiteral::Unit),
                    ResolvedType::Unknown,
                );
            }
            let signature = match info {
                SymbolInfo::Function { signature, .. } => Some(signature.clone()),
                SymbolInfo::Variable {
                    ty: ResolvedType::Function(signature),
                    ..
                } => Some(signature.clone()),
                _ => None,
            };
            if let Some(signature) = signature {
                let type_args = if let syn::Expr::Path(p) = &*expr.func {
                    self.extract_type_args_from_path(&p.path)
                } else {
                    vec![]
                };
                let return_type = *signature.return_type;
                return (
                    ResolvedExpressionKind::FunctionCall {
                        function_id: *id,
                        args,
                        type_args,
                    },
                    return_type,
                );
            }
        }

        // General path: any expression whose resolved type is `Function(..)`
        // can be invoked. This covers closure variables, field accesses,
        // method-call results, parenthesised closures, etc.
        let return_type = match &callee_expr.resolved_type {
            ResolvedType::Function(sig) => (*sig.return_type).clone(),
            // Unknown callee — emit the call anyway with Unknown return so
            // semantic analysis continues. This matches the codegen guards
            // for Unknown leaves elsewhere.
            ResolvedType::Unknown => ResolvedType::Unknown,
            other => {
                eprintln!(
                    "Error: Cannot call expression of type `{:?}` — not a function.",
                    other
                );
                ResolvedType::Unknown
            }
        };

        (
            ResolvedExpressionKind::DynamicCall {
                callee: Box::new(callee_expr),
                args,
            },
            return_type,
        )
    }

    /// Extract type arguments from a path (e.g., `collect::<Vec<_>>()`)
    fn extract_type_args_from_path(&mut self, path: &syn::Path) -> Vec<ResolvedType> {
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

    /// Try to handle prelude enum variants (Some, None, Ok, Err).
    /// Uses `expected` (from context or function return type) to fill in unknown generic params.
    fn try_prelude_enum_variant(
        &self,
        name: &str,
        args: Vec<ResolvedExpression>,
        expected: Option<&ResolvedType>,
    ) -> Option<(ResolvedExpressionKind, ResolvedType)> {
        use crate::registry::{GenericParam, GenericType, SymbolId};

        // Helper: extract generic params from an expected type matching a given name
        let expected_params = |type_name: &str| -> Option<&Vec<GenericParam>> {
            if let Some(ResolvedType::Generic(generic)) = expected
                && generic.base.name == type_name
            {
                return Some(&generic.params);
            }
            None
        };

        // Helper: extract the Nth type param, or Unknown
        let nth_type_param = |params: Option<&Vec<GenericParam>>, n: usize| -> ResolvedType {
            params
                .and_then(|p| p.get(n))
                .and_then(|p| {
                    if let GenericParam::Type(t) = p {
                        Some(t.clone())
                    } else {
                        None
                    }
                })
                .unwrap_or(ResolvedType::Unknown)
        };

        let module_id = self.module().id;
        let make_named = |name: &str| NamedType {
            name: name.to_string(),
            id: SymbolId::stdlib_placeholder(),
            module: module_id,
        };

        match name {
            "Some" => {
                let inner_type = args
                    .first()
                    .map(|arg| arg.resolved_type.clone())
                    .unwrap_or_else(|| nth_type_param(expected_params("Option"), 0));

                let option_type = ResolvedType::Generic(GenericType {
                    base: Box::new(make_named("Option")),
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
                // Use expected Option<T> to infer T, otherwise Unknown
                let inner_type = nth_type_param(expected_params("Option"), 0);

                let option_type = ResolvedType::Generic(GenericType {
                    base: Box::new(make_named("Option")),
                    params: vec![GenericParam::Type(inner_type)],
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
                let ok_type = args
                    .first()
                    .map(|arg| arg.resolved_type.clone())
                    .unwrap_or_else(|| nth_type_param(expected_params("Result"), 0));
                // Infer E from expected Result<T, E>
                let err_type = nth_type_param(expected_params("Result"), 1);

                let result_type = ResolvedType::Generic(GenericType {
                    base: Box::new(make_named("Result")),
                    params: vec![GenericParam::Type(ok_type), GenericParam::Type(err_type)],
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
                let err_type = args
                    .first()
                    .map(|arg| arg.resolved_type.clone())
                    .unwrap_or_else(|| nth_type_param(expected_params("Result"), 1));
                // Infer T from expected Result<T, E>
                let ok_type = nth_type_param(expected_params("Result"), 0);

                let result_type = ResolvedType::Generic(GenericType {
                    base: Box::new(make_named("Result")),
                    params: vec![GenericParam::Type(ok_type), GenericParam::Type(err_type)],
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

    /// Extract the inner element type from a container type.
    /// For example: Vec<i32> -> i32, Box<String> -> String, [[T; C]; R] -> T
    fn extract_element_type(ty: &ResolvedType) -> ResolvedType {
        match ty {
            ResolvedType::Generic(generic_ty) => {
                // For generic types, extract the first type parameter
                generic_ty
                    .params
                    .iter()
                    .find_map(|p| {
                        if let GenericParam::Type(inner) = p {
                            Some(Self::extract_element_type(inner))
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| ty.clone())
            }
            ResolvedType::Slice(elem)
            | ResolvedType::Reference(crate::registry::ReferenceType {
                element_type: elem, ..
            }) => Self::extract_element_type(elem),
            ResolvedType::Array { element_type, .. } => Self::extract_element_type(element_type),
            _ => ty.clone(),
        }
    }

    /// Infer Map<K, V> type parameters from an array literal argument.
    /// For HashMap::from([("a", 1), ("b", 2)]), extract K=String, V=Number from the first tuple.
    fn infer_map_types_from_array(&self, arg: &ResolvedExpression) -> Option<Vec<GenericParam>> {
        // Check if the argument is an array type with tuple elements
        match &arg.resolved_type {
            ResolvedType::Array { element_type, .. } => {
                // Element type should be a tuple (K, V)
                if let ResolvedType::Tuple(tuple_elems) = element_type.as_ref()
                    && tuple_elems.len() == 2
                {
                    return Some(vec![
                        GenericParam::Type(tuple_elems[0].clone()),
                        GenericParam::Type(tuple_elems[1].clone()),
                    ]);
                }
            }
            ResolvedType::Slice(element_type) => {
                // Element type should be a tuple (K, V)
                if let ResolvedType::Tuple(tuple_elems) = element_type.as_ref()
                    && tuple_elems.len() == 2
                {
                    return Some(vec![
                        GenericParam::Type(tuple_elems[0].clone()),
                        GenericParam::Type(tuple_elems[1].clone()),
                    ]);
                }
            }
            _ => {}
        }

        // Also check if the expression itself is an ArrayLiteral
        if let ResolvedExpressionKind::ArrayLiteral(elements) = &arg.kind
            && let Some(first_elem) = elements.first()
            && let ResolvedType::Tuple(tuple_elems) = &first_elem.resolved_type
            && tuple_elems.len() == 2
        {
            return Some(vec![
                GenericParam::Type(tuple_elems[0].clone()),
                GenericParam::Type(tuple_elems[1].clone()),
            ]);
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
        expected: Option<&ResolvedType>,
    ) -> Option<ResolvedType> {
        let expected = expected?;

        // For Map::from(array), expect array of (K, V) tuples
        if matches!(type_name, "HashMap" | "BTreeMap")
            && method_name == "from"
            && let ResolvedType::Generic(g) = expected
            && g.params.len() >= 2
            && let (Some(GenericParam::Type(k)), Some(GenericParam::Type(v))) =
                (g.params.first(), g.params.get(1))
        {
            // Expected array element type is (K, V)
            return Some(ResolvedType::Array {
                element_type: Box::new(ResolvedType::Tuple(vec![k.clone(), v.clone()])),
                length: 0, // Length is unknown at this point
            });
        }

        // For Set::from(array), expect array of T
        if matches!(type_name, "HashSet" | "BTreeSet")
            && method_name == "from"
            && let ResolvedType::Generic(g) = expected
            && let Some(GenericParam::Type(elem_type)) = g.params.first()
        {
            return Some(ResolvedType::Array {
                element_type: Box::new(elem_type.clone()),
                length: 0,
            });
        }

        None
    }

    /// Try to handle standard library type constructors with expected type hint.
    fn try_std_type_constructor_with_expected(
        &self,
        type_name: &str,
        method_name: &str,
        args: Vec<ResolvedExpression>,
        turbofish_args: Vec<GenericParam>,
        expected: Option<&ResolvedType>,
    ) -> Option<(ResolvedExpressionKind, ResolvedType)> {
        // Check if this type exists in the database or is a known primitive
        let is_db_type = self
            .resolve_from_db(type_name)
            .map(|s| matches!(s, SymbolInfo::Struct { .. } | SymbolInfo::Enum { .. }))
            .unwrap_or(false);

        // Fallback: Check hardcoded list for when database is not available
        let is_hardcoded_std_type = matches!(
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

        let is_std_type = is_db_type || is_hardcoded_std_type;

        // Check if this method is a constructor by querying database or using fallback list
        let is_db_constructor = self.find_method_from_db(type_name, method_name).is_some();

        let is_hardcoded_constructor = matches!(
            method_name,
            "new" | "from" | "with_capacity" | "default" | "from_iter" | "now" | "UNIX_EPOCH"
        );

        let is_constructor = is_db_constructor || is_hardcoded_constructor;

        if is_std_type && is_constructor {
            let return_type = match type_name {
                "i64" | "u64" | "i128" | "u128" => {
                    ResolvedType::Primitive(crate::registry::PrimitiveType::BigInt)
                }
                "i8" | "i16" | "i32" | "u8" | "u16" | "u32" | "usize" | "isize" | "f32" | "f64" => {
                    ResolvedType::Primitive(crate::registry::PrimitiveType::Number)
                }
                "bool" => ResolvedType::Primitive(crate::registry::PrimitiveType::Bool),
                "char" => ResolvedType::Primitive(crate::registry::PrimitiveType::Char),
                "String" => ResolvedType::Primitive(crate::registry::PrimitiveType::String),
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
                            .unwrap_or_else(|| {
                                vec![
                                    GenericParam::Type(ResolvedType::Unknown),
                                    GenericParam::Type(ResolvedType::Unknown),
                                ]
                            })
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
                            module: self.module().id,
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
                            module: self.module().id,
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
                            module: self.module().id,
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
                            module: self.module().id,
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

    /// Try to recognize expanded macro forms and convert them to MacroCall expressions.
    ///
    /// After `cargo expand`, macros like `println!`, `format!`, etc. are expanded to:
    /// - `println!("Hello {}", x)` -> `{ ::std::io::_print(format_args!("Hello {}\n", x)); }`
    /// - `eprintln!("Error")` -> `{ ::std::io::_eprint(format_args!("Error\n")); }`
    /// - `format!("Value: {}", v)` -> `::alloc::fmt::format(format_args!("Value: {}", v))`
    fn try_expanded_macro_form(
        &mut self,
        expr: &syn::ExprCall,
    ) -> Option<(ResolvedExpressionKind, ResolvedType)> {
        // Check if the callee is a path expression
        let syn::Expr::Path(path_expr) = &*expr.func else {
            return None;
        };

        let path = &path_expr.path;
        let full_path: String = path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect::<Vec<_>>()
            .join("::");

        // Determine which macro this expanded from
        let macro_name = match full_path.as_str() {
            "std::io::_print" | "::std::io::_print" => "println",
            "std::io::_eprint" | "::std::io::_eprint" => "eprintln",
            "alloc::fmt::format" | "::alloc::fmt::format" => "format",
            // Handle ::alloc::__export::must_use wrapper - look inside for the real call
            "alloc::__export::must_use" | "::alloc::__export::must_use" => {
                return self.try_must_use_wrapper(expr);
            }
            // Panic macros
            "core::panicking::panic" | "::core::panicking::panic" => {
                return self.try_panic_simple(expr);
            }
            "core::panicking::panic_fmt" | "::core::panicking::panic_fmt" => "panic",
            _ => return None,
        };

        // The argument should be a format_args!() macro call
        let format_args_expr = expr.args.first()?;

        // Extract format string and arguments from format_args! macro
        let (mut format_string, args) = self.extract_format_args(format_args_expr)?;

        // For println!/eprintln!, strip trailing \n since console.log adds its own newline
        if matches!(macro_name, "println" | "eprintln") {
            format_string = format_string.trim_end_matches('\n').to_string();
        }

        // Determine return type
        let return_type = match macro_name {
            "format" => ResolvedType::Primitive(PrimitiveType::String),
            "panic" => ResolvedType::Never, // panic! never returns
            _ => ResolvedType::Unit,        // println, eprintln return ()
        };

        Some((
            ResolvedExpressionKind::MacroCall {
                name: macro_name.to_string(),
                format_string: Some(format_string),
                args,
            },
            return_type,
        ))
    }

    /// Extract the format string and arguments from a format_args! macro expression.
    fn extract_format_args(
        &mut self,
        expr: &syn::Expr,
    ) -> Option<(String, Vec<ResolvedExpression>)> {
        // format_args! appears as a Macro expression after expansion
        let syn::Expr::Macro(macro_expr) = expr else {
            return None;
        };

        let macro_name = macro_expr
            .mac
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())?;

        if macro_name != "format_args" {
            return None;
        }

        // Parse the tokens of format_args!
        let tokens_str = macro_expr.mac.tokens.to_string();
        let tokens_str = tokens_str.trim();

        if tokens_str.is_empty() {
            return Some((String::new(), Vec::new()));
        }

        // Split by commas (being careful about nested structures)
        let parts = self.split_format_args_tokens(tokens_str);

        let mut format_string = String::new();
        let mut args = Vec::new();
        let mut start_idx = 0;

        // First part should be the format string
        if !parts.is_empty() {
            let first = parts[0].trim();
            if first.starts_with('"') || first.starts_with("r#") || first.starts_with("r\"") {
                format_string = self.extract_string_literal_content(first);
                start_idx = 1;
            }
        }

        // Parse remaining arguments as expressions
        for part in parts.iter().skip(start_idx) {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }

            // Try to parse as a syn expression
            if let Ok(parsed_expr) = syn::parse_str::<syn::Expr>(part) {
                args.push(self.analyze_expr(&parsed_expr));
            }
        }

        Some((format_string, args))
    }

    /// Split format_args! tokens by commas, respecting nested structures
    fn split_format_args_tokens(&self, s: &str) -> Vec<String> {
        let mut parts = Vec::new();
        let mut current = String::new();
        let mut depth: usize = 0;
        let mut in_string = false;
        let mut escape_next = false;

        for c in s.chars() {
            if escape_next {
                current.push(c);
                escape_next = false;
                continue;
            }

            match c {
                '\\' if in_string => {
                    current.push(c);
                    escape_next = true;
                }
                '"' => {
                    in_string = !in_string;
                    current.push(c);
                }
                '(' | '[' | '{' | '<' if !in_string => {
                    depth += 1;
                    current.push(c);
                }
                ')' | ']' | '}' | '>' if !in_string => {
                    depth = depth.saturating_sub(1);
                    current.push(c);
                }
                ',' if depth == 0 && !in_string => {
                    parts.push(current.trim().to_string());
                    current = String::new();
                }
                _ => {
                    current.push(c);
                }
            }
        }

        if !current.trim().is_empty() {
            parts.push(current.trim().to_string());
        }

        parts
    }

    /// Extract content from a Rust string literal
    fn extract_string_literal_content(&self, s: &str) -> String {
        let s = s.trim();
        if s.starts_with("r#\"") && s.ends_with("\"#") {
            // Raw string: r#"content"#
            s[3..s.len() - 2].to_string()
        } else if s.starts_with("r\"") && s.ends_with('"') {
            // Raw string: r"content"
            s[2..s.len() - 1].to_string()
        } else if s.starts_with('"') && s.ends_with('"') {
            // Regular string: "content"
            let content = &s[1..s.len() - 1];
            content
                .replace("\\n", "\n")
                .replace("\\t", "\t")
                .replace("\\r", "\r")
                .replace("\\\"", "\"")
                .replace("\\\\", "\\")
        } else {
            s.to_string()
        }
    }

    /// Handle ::core::panicking::panic("message") - simple panic with a string literal
    fn try_panic_simple(
        &mut self,
        expr: &syn::ExprCall,
    ) -> Option<(ResolvedExpressionKind, ResolvedType)> {
        // Get the first argument which should be a string literal
        let arg = expr.args.first()?;

        let message = if let syn::Expr::Lit(lit_expr) = arg {
            if let syn::Lit::Str(lit_str) = &lit_expr.lit {
                lit_str.value()
            } else {
                "panic".to_string()
            }
        } else {
            "panic".to_string()
        };

        Some((
            ResolvedExpressionKind::MacroCall {
                name: "panic".to_string(),
                format_string: Some(message),
                args: vec![],
            },
            ResolvedType::Never,
        ))
    }

    /// Handle ::alloc::__export::must_use wrapper which wraps format! calls
    /// must_use({ ::alloc::fmt::format(...) }) -> unwrap and process the inner call
    fn try_must_use_wrapper(
        &mut self,
        expr: &syn::ExprCall,
    ) -> Option<(ResolvedExpressionKind, ResolvedType)> {
        // Get the first argument which should be a block containing the format call
        let arg = expr.args.first()?;

        // It should be a block expression
        let syn::Expr::Block(block_expr) = arg else {
            return None;
        };

        // Get the last expression in the block (the return value)
        let inner_expr = block_expr.block.stmts.last()?;

        // It should be an expression statement without semicolon
        let syn::Stmt::Expr(inner_call, None) = inner_expr else {
            return None;
        };

        // It should be a Call expression
        let syn::Expr::Call(inner_call) = inner_call else {
            return None;
        };

        // Try to process it as an expanded macro form
        self.try_expanded_macro_form(inner_call)
    }

    /// Find an impl method by type name and method name.
    /// Searches the symbol table for a function with matching owner_type and name.
    fn find_impl_method(&self, type_name: &str, method_name: &str) -> Option<SymbolId> {
        for (id, info) in self.module().symbol_table.iter() {
            if let SymbolInfo::Function {
                name,
                owner_type: Some(owner),
                ..
            } = info
                && owner == type_name
                && name == method_name
            {
                return Some(*id);
            }
        }
        None
    }

    /// Check if a module name corresponds to a JavaScript Web API global.
    /// Returns the JavaScript global name and the expected return type if matched.
    ///
    /// Supports:
    /// - `document` -> `document` (DOM methods)
    /// - `window` -> `window` (window methods)
    /// - `console` -> `console` (console methods)
    /// - `local_storage` -> `localStorage` (Web Storage API)
    /// - `session_storage` -> `sessionStorage` (Web Storage API)
    fn try_web_api_global(module_name: &str, method_name: &str) -> Option<(String, ResolvedType)> {
        // Map Rust module names to JavaScript global names
        let global_name = match module_name {
            "document" => "document",
            "window" => "window",
            "console" => "console",
            "local_storage" => "localStorage",
            "session_storage" => "sessionStorage",
            _ => return None,
        };

        // Determine return type based on the method
        let return_type = match (module_name, method_name) {
            // Document methods
            ("document", "get_element_by_id") => {
                // Returns Option<Element>, but for now we'll use Unknown
                // since we don't have full DOM type support
                ResolvedType::Unknown
            }
            ("document", "query_selector") => ResolvedType::Unknown,
            ("document", "query_selector_all") => ResolvedType::Unknown,
            ("document", "create_element") => ResolvedType::Unknown,
            ("document", "create_text_node") => ResolvedType::Unknown,
            ("document", "get_elements_by_tag_name") => ResolvedType::Unknown,
            ("document", "get_elements_by_class_name") => ResolvedType::Unknown,

            // Window methods
            ("window", "alert") => ResolvedType::Unit,
            ("window", "confirm") => ResolvedType::Primitive(PrimitiveType::Bool),
            ("window", "prompt") => ResolvedType::Unknown, // Option<String>
            ("window", "set_timeout") => ResolvedType::Primitive(PrimitiveType::Number),
            ("window", "clear_timeout") => ResolvedType::Unit,
            ("window", "set_interval") => ResolvedType::Primitive(PrimitiveType::Number),
            ("window", "clear_interval") => ResolvedType::Unit,
            ("window", "request_animation_frame") => ResolvedType::Primitive(PrimitiveType::Number),
            ("window", "cancel_animation_frame") => ResolvedType::Unit,
            ("window", "scroll_to") => ResolvedType::Unit,
            ("window", "scroll_by") => ResolvedType::Unit,
            ("window", "inner_width") => ResolvedType::Primitive(PrimitiveType::Number),
            ("window", "inner_height") => ResolvedType::Primitive(PrimitiveType::Number),

            // Console methods
            ("console", "log") => ResolvedType::Unit,
            ("console", "error") => ResolvedType::Unit,
            ("console", "warn") => ResolvedType::Unit,
            ("console", "info") => ResolvedType::Unit,
            ("console", "debug") => ResolvedType::Unit,
            ("console", "trace") => ResolvedType::Unit,
            ("console", "clear") => ResolvedType::Unit,
            ("console", "count") => ResolvedType::Unit,
            ("console", "count_reset") => ResolvedType::Unit,
            ("console", "group") => ResolvedType::Unit,
            ("console", "group_collapsed") => ResolvedType::Unit,
            ("console", "group_end") => ResolvedType::Unit,
            ("console", "time") => ResolvedType::Unit,
            ("console", "time_end") => ResolvedType::Unit,
            ("console", "time_log") => ResolvedType::Unit,

            // LocalStorage/SessionStorage methods
            ("local_storage" | "session_storage", "get_item") => ResolvedType::Unknown, // Option<String>
            ("local_storage" | "session_storage", "set_item") => ResolvedType::Unit,
            ("local_storage" | "session_storage", "remove_item") => ResolvedType::Unit,
            ("local_storage" | "session_storage", "clear") => ResolvedType::Unit,
            ("local_storage" | "session_storage", "key") => ResolvedType::Unknown, // Option<String>
            ("local_storage" | "session_storage", "length") => {
                ResolvedType::Primitive(PrimitiveType::Number)
            }

            // Default: assume it's a valid method but with unknown return type
            _ => ResolvedType::Unknown,
        };

        Some((global_name.to_string(), return_type))
    }
}
