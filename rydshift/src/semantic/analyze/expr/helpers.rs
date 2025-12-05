use crate::registry::{GenericParam, GenericType, NamedType, PrimitiveType, ResolvedType, SemanticAnalyzer};
use crate::semantic::{JsGlobalConstant, ResolvedExpression, ResolvedExpressionKind};
use std::collections::HashMap;

/// Smart pointer types that can be dereferenced
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmartPointerType {
    Box,
    Rc,
    Arc,
    RefCell,
    Cell,
}

impl SmartPointerType {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "Box" => Some(Self::Box),
            "Rc" => Some(Self::Rc),
            "Arc" => Some(Self::Arc),
            "RefCell" => Some(Self::RefCell),
            "Cell" => Some(Self::Cell),
            _ => None,
        }
    }
}

/// Methods with generic return types that require bidirectional type inference.
/// These methods have return types that cannot be determined from the receiver alone
/// and require context (type annotation, struct field type, function parameter type) to resolve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenericReturnMethod {
    /// `.into()` - converts to any compatible type
    Into,
    /// `.try_into()` - fallible conversion
    TryInto,
    /// `Default::default()` - creates default value of contextual type
    Default,
    /// `.unwrap_or_default()` - returns default of inner type
    UnwrapOrDefault,
    /// `.collect()` - collects iterator into contextual collection type
    Collect,
    /// `FromIterator::from_iter()` - creates collection from iterator
    FromIterator,
    /// `.parse()` - parses string into contextual type
    Parse,
    /// `.cloned()` - clones iterator elements
    Cloned,
    /// `.copied()` - copies iterator elements
    Copied,
}

impl GenericReturnMethod {
    /// Returns the method enum variant if this method name has a generic return type
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "into" => Some(Self::Into),
            "try_into" => Some(Self::TryInto),
            "default" => Some(Self::Default),
            "unwrap_or_default" => Some(Self::UnwrapOrDefault),
            "collect" => Some(Self::Collect),
            "from_iter" => Some(Self::FromIterator),
            "parse" => Some(Self::Parse),
            "cloned" => Some(Self::Cloned),
            "copied" => Some(Self::Copied),
            _ => None,
        }
    }

    /// Returns true if this method should use the expected type as-is
    pub fn uses_expected_directly(&self) -> bool {
        matches!(
            self,
            Self::Into | Self::Default | Self::Parse | Self::Collect | Self::FromIterator
        )
    }
}


impl<'a> SemanticAnalyzer<'a> {
    /// Converts a ResolvedType to a path string suitable for registry lookup.
    ///
    /// For primitives, returns the Rust primitive name (e.g., "i32", "bool").
    /// For named/generic types, returns the type name (e.g., "Vec", "Option").
    pub(crate) fn resolved_type_to_registry_path(ty: &ResolvedType) -> Option<String> {
        match ty {
            ResolvedType::Named(n) => Some(n.name.clone()),
            ResolvedType::Generic(g) => Some(g.base.name.clone()),
            ResolvedType::Primitive(p) => Some(Self::primitive_to_registry_path(p)),
            ResolvedType::Reference(r) => Self::resolved_type_to_registry_path(&r.element_type),
            _ => None,
        }
    }

    /// Maps a semantic PrimitiveType to a Rust primitive type name for registry lookup.
    fn primitive_to_registry_path(p: &PrimitiveType) -> String {
        // We use the most common Rust primitive for each semantic type
        match p {
            PrimitiveType::String => "str".to_string(),
            PrimitiveType::Char => "char".to_string(),
            PrimitiveType::Bool => "bool".to_string(),
            // For Number, use i32 as the canonical lookup type
            // Registry has methods on i32, u32, f64, etc. - most are identical
            PrimitiveType::Number => "i32".to_string(),
            // For BigInt, use i64 as the canonical lookup type
            PrimitiveType::BigInt => "i64".to_string(),
        }
    }

    /// Builds a mapping from generic parameter names (like "T", "K", "V") to actual types
    /// based on the receiver type's generic arguments.
    ///
    /// For example, if `receiver_type` is `Option<String>`, this returns `{"T" => String}`.
    /// For `HashMap<String, i32>`, this returns `{"K" => String, "V" => i32}`.
    ///
    /// This uses heuristic naming conventions. For more accurate bindings when trait
    /// implementations are involved, use `build_generic_bindings_for_trait` which
    /// consults the registry's `generic_param_indices`.
    pub(crate) fn build_generic_bindings(
        &self,
        receiver_type: &ResolvedType,
    ) -> HashMap<String, ResolvedType> {
        let mut bindings = HashMap::new();

        if let ResolvedType::Generic(g) = receiver_type {
            // Common generic parameter naming conventions
            let param_names = match g.base.name.as_str() {
                "Option" | "Box" | "Rc" | "Arc" | "RefCell" | "Cell" | "Mutex" | "RwLock"
                | "Vec" | "VecDeque" | "LinkedList" | "BinaryHeap" | "HashSet" | "BTreeSet" => {
                    vec!["T"]
                }
                "HashMap" | "BTreeMap" => vec!["K", "V"],
                "Result" => vec!["T", "E"],
                _ => {
                    // Fall back to T, U, V, ... for unknown types
                    let letters: Vec<&str> = vec!["T", "U", "V", "W", "X", "Y", "Z"];
                    letters.into_iter().take(g.params.len()).collect()
                }
            };

            for (i, param_name) in param_names.iter().enumerate() {
                if let Some(GenericParam::Type(ty)) = g.params.get(i) {
                    bindings.insert(param_name.to_string(), ty.clone());
                }
            }
        }

        bindings
    }

    /// Builds generic bindings using the database's trait implementation data.
    ///
    /// This is more accurate than `build_generic_bindings` because it uses the actual
    /// generic parameter names from the impl block rather than heuristic naming conventions.
    ///
    /// Falls back to `build_generic_bindings` if database data is not available.
    pub(crate) fn build_generic_bindings_for_trait(
        &self,
        receiver_type: &ResolvedType,
        trait_path: &str,
    ) -> HashMap<String, ResolvedType> {
        let type_name = match receiver_type {
            ResolvedType::Named(n) => &n.name,
            ResolvedType::Generic(g) => &g.base.name,
            _ => return self.build_generic_bindings(receiver_type),
        };

        // Try DB lookup (unified storage)
        if let Some(impl_info) = self.get_trait_impl_from_db(type_name, trait_path) {
            // DB-based ImplInfo uses generic_bindings directly
            if !impl_info.generic_bindings.is_empty() {
                return impl_info.generic_bindings;
            }
        }

        // Fall back to heuristic bindings
        self.build_generic_bindings(receiver_type)
    }

    /// Substitutes generic type parameters in a ResolvedType with actual types.
    ///
    /// This is used when the DB returns a type with generic parameters that need
    /// to be substituted with actual types from the receiver.
    pub(crate) fn substitute_generics(
        &self,
        ty: ResolvedType,
        bindings: &HashMap<String, ResolvedType>,
    ) -> ResolvedType {
        match ty {
            ResolvedType::Named(named) => {
                // Check if the name is a generic parameter
                if let Some(resolved) = bindings.get(&named.name) {
                    return resolved.clone();
                }
                ResolvedType::Named(named)
            }
            ResolvedType::Generic(generic) => {
                // Substitute in the generic parameters
                let new_params: Vec<GenericParam> = generic
                    .params
                    .into_iter()
                    .map(|p| match p {
                        GenericParam::Type(t) => {
                            GenericParam::Type(self.substitute_generics(t, bindings))
                        }
                        GenericParam::Lifetime(l) => GenericParam::Lifetime(l),
                        GenericParam::Const(c) => GenericParam::Const(c),
                    })
                    .collect();

                ResolvedType::Generic(GenericType {
                    base: generic.base,
                    params: new_params,
                })
            }
            ResolvedType::Reference(ref_type) => {
                let inner = self.substitute_generics(*ref_type.element_type, bindings);
                ResolvedType::Reference(crate::registry::ReferenceType {
                    element_type: Box::new(inner),
                    is_mutable: ref_type.is_mutable,
                    lifetime: ref_type.lifetime,
                })
            }
            ResolvedType::Tuple(types) => ResolvedType::Tuple(
                types
                    .into_iter()
                    .map(|t| self.substitute_generics(t, bindings))
                    .collect(),
            ),
            ResolvedType::Array { element_type, length } => ResolvedType::Array {
                element_type: Box::new(self.substitute_generics(*element_type, bindings)),
                length,
            },
            ResolvedType::Slice(inner) => {
                ResolvedType::Slice(Box::new(self.substitute_generics(*inner, bindings)))
            }
            // Other types don't need substitution
            other => other,
        }
    }

    /// Gets the inner type of a reference type (dereference)
    pub(crate) fn get_dereferenced_type(
        &self,
        ty: &ResolvedType,
    ) -> Option<ResolvedType> {
        match ty {
            ResolvedType::Reference(ref_type) => Some((*ref_type.element_type).clone()),
            ResolvedType::Generic(generic) => {
                // Handle Box<T>, Rc<T>, Arc<T>, etc.
                if SmartPointerType::from_str(&generic.base.name).is_some() {
                    if let Some(crate::registry::GenericParam::Type(inner)) = generic.params.first()
                    {
                        Some(inner.clone())
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Unifies types from a vector of types (for match arms, loop breaks, etc.)
    pub(crate) fn unify_branch_types_for_vec(
        &self,
        types: Vec<ResolvedType>,
    ) -> Option<ResolvedType> {
        if types.is_empty() {
            return None;
        }

        let mut result = types[0].clone();
        for ty in types.iter().skip(1) {
            result = self.unify_two_types(&result, ty);
        }
        Some(result)
    }

    /// Unifies two types, finding a common type between them
    pub(crate) fn unify_two_types(
        &self,
        a: &ResolvedType,
        b: &ResolvedType,
    ) -> ResolvedType {
        if a == b {
            return a.clone();
        }
        if *a == ResolvedType::Never {
            return b.clone();
        }
        if *b == ResolvedType::Never {
            return a.clone();
        }
        if *a == ResolvedType::Unknown || *b == ResolvedType::Unknown {
            return ResolvedType::Unknown;
        }
        // Types are incompatible - return the first
        a.clone()
    }
    /// Try to handle stdlib constants like SystemTime::UNIX_EPOCH, std::f64::consts::PI, etc.
    pub fn try_std_constant(
        &self,
        type_name: &str,
        const_name: &str,
    ) -> Option<(ResolvedExpressionKind, ResolvedType)> {
        // SystemTime::UNIX_EPOCH
        if type_name == "SystemTime" && const_name == "UNIX_EPOCH" {
            return Some((
                ResolvedExpressionKind::StdTypeConstructor {
                    type_name: "SystemTime".to_string(),
                    method_name: "UNIX_EPOCH".to_string(),
                    args: vec![],
                },
                ResolvedType::Unknown,
            ));
        }

        // f64::consts or similar - these are typically accessed through std::f64::consts::PI
        if matches!(type_name, "f64" | "f32") {
            let js_const = match const_name {
                "PI" => Some(JsGlobalConstant::MathPi),
                "E" => Some(JsGlobalConstant::MathE),
                "TAU" => Some(JsGlobalConstant::MathTau),
                "SQRT_2" => Some(JsGlobalConstant::MathSqrt2),
                "LN_2" => Some(JsGlobalConstant::MathLn2),
                "LN_10" => Some(JsGlobalConstant::MathLn10),
                _ => None,
            };
            if let Some(constant) = js_const {
                return Some((
                    ResolvedExpressionKind::JsGlobalConstant(constant),
                    ResolvedType::Primitive(PrimitiveType::Number),
                ));
            }
        }

        None
    }

    /// Coerces an expression's type to match a target type when they are compatible
    /// but different (e.g., Number → BigInt). This updates the expression's
    /// `resolved_type` in place, enabling correct code generation.
    ///
    /// For tuple/array expressions, this recursively coerces child elements.
    pub(crate) fn coerce_to_type(expr: &mut ResolvedExpression, target: &ResolvedType) {
        // Skip if already matching or target is Unknown/Never
        if expr.resolved_type == *target
            || matches!(target, ResolvedType::Unknown | ResolvedType::Never)
        {
            return;
        }

        // Handle primitive coercion (Number → BigInt)
        if let (
            ResolvedType::Primitive(PrimitiveType::Number),
            ResolvedType::Primitive(PrimitiveType::BigInt),
        ) = (&expr.resolved_type, target)
        {
            expr.resolved_type = target.clone();
            return;
        }

        // Handle tuple coercion: coerce each element recursively
        if let (ResolvedType::Tuple(src_elems), ResolvedType::Tuple(target_elems)) =
            (&expr.resolved_type, target)
            && src_elems.len() == target_elems.len()
        {
            // Coerce inner elements if this is a TupleLiteral
            if let ResolvedExpressionKind::TupleLiteral(elements) = &mut expr.kind {
                for (elem, target_elem_type) in elements.iter_mut().zip(target_elems.iter()) {
                    Self::coerce_to_type(elem, target_elem_type);
                }
            }
            // Update the expression's type to the target tuple type
            expr.resolved_type = target.clone();
        }
    }

    /// Determines if a type should be updated based on an expected type.
    /// Returns true if the current type has Unknown parameters that the expected type could resolve.
    pub(crate) fn should_update_type(
        &self,
        current: &ResolvedType,
        expected: &ResolvedType,
    ) -> bool {
        match (current, expected) {
            // Direct Unknown should be updated
            (ResolvedType::Unknown, _) => true,

            // Generic types with Unknown params should be updated if expected has same base type
            (ResolvedType::Generic(curr_g), ResolvedType::Generic(exp_g)) => {
                // Same base type, check if any current params are Unknown
                if curr_g.base.name == exp_g.base.name {
                    curr_g
                        .params
                        .iter()
                        .any(|p| matches!(p, GenericParam::Type(ResolvedType::Unknown)))
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    /// Check if a type implements a given trait.
    /// Returns true if the type implements the trait (either via local impls or registry).
    pub(crate) fn type_implements_trait(&self, ty: &ResolvedType, trait_name: &str) -> bool {
        use crate::registry::SymbolInfo;

        // Get the type path for lookup
        let type_path = match ty {
            ResolvedType::Named(n) => &n.name,
            ResolvedType::Generic(g) => &g.base.name,
            ResolvedType::Primitive(_) => {
                // Primitives implement common traits
                return self.primitive_implements_trait(ty, trait_name);
            }
            _ => return false,
        };

        // Check local symbol table first
        if let Some(id) = self.resolve_in_scope(type_path)
            && let Some(info) = self.module().symbol_table.get(id)
        {
            let implemented_traits = match info {
                SymbolInfo::Struct {
                    implemented_traits, ..
                } => Some(implemented_traits),
                SymbolInfo::Enum {
                    implemented_traits, ..
                } => Some(implemented_traits),
                SymbolInfo::Union {
                    implemented_traits, ..
                } => Some(implemented_traits),
                _ => None,
            };

            if let Some(traits) = implemented_traits {
                for impl_info in traits.values() {
                    if impl_info.trait_name == trait_name {
                        return true;
                    }
                }
            }
        }

        // Check database (unified storage)
        self.type_implements_trait_in_db(type_path, trait_name)
    }

    /// Check if a primitive type implements a trait (hardcoded for common cases)
    fn primitive_implements_trait(&self, ty: &ResolvedType, trait_name: &str) -> bool {
        match trait_name {
            // All primitives implement these
            "Copy" | "Clone" | "Debug" | "PartialEq" | "Eq" | "Hash" => true,
            // Numeric traits
            "Add" | "Sub" | "Mul" | "Div" | "Rem" => {
                matches!(
                    ty,
                    ResolvedType::Primitive(PrimitiveType::Number | PrimitiveType::BigInt)
                )
            }
            "Neg" => {
                matches!(
                    ty,
                    ResolvedType::Primitive(PrimitiveType::Number | PrimitiveType::BigInt)
                )
            }
            "Not" => matches!(ty, ResolvedType::Primitive(PrimitiveType::Bool)),
            "PartialOrd" | "Ord" => {
                matches!(
                    ty,
                    ResolvedType::Primitive(
                        PrimitiveType::Number | PrimitiveType::BigInt | PrimitiveType::String
                    )
                )
            }
            "Default" => true, // All primitives have defaults
            _ => false,
        }
    }
}
