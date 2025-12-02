use crate::semantic::{
    GenericParam, JsGlobalConstant, PrimitiveType, ResolvedExpression, ResolvedExpressionKind,
    ResolvedLiteral, ResolvedType, SemanticAnalyzer,
};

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

/// Standard library math constants
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MathConstant {
    Pi,
    E,
    Tau,
    Sqrt2,
    Ln2,
    Ln10,
}

impl MathConstant {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "PI" => Some(Self::Pi),
            "E" => Some(Self::E),
            "TAU" => Some(Self::Tau),
            "SQRT_2" => Some(Self::Sqrt2),
            "LN_2" => Some(Self::Ln2),
            "LN_10" => Some(Self::Ln10),
            _ => None,
        }
    }

    pub fn to_js(&self) -> &'static str {
        match self {
            Self::Pi => "Math.PI",
            Self::E => "Math.E",
            Self::Tau => "(2 * Math.PI)",
            Self::Sqrt2 => "Math.SQRT2",
            Self::Ln2 => "Math.LN2",
            Self::Ln10 => "Math.LN10",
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
        matches!(self, Self::Into | Self::Default | Self::Parse | Self::Collect | Self::FromIterator)
    }
}

/// Common method names with known return type patterns
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnownMethod {
    // Methods that return the same type
    ToString,
    Clone,
    // Methods that return number
    Len,
    // Methods that return bool
    IsEmpty,
    Contains,
    StartsWith,
    EndsWith,
    // Methods that return unit
    Push,
    Pop,
    Clear,
    Insert,
    Remove,
    // Iterator methods
    Iter,
    IntoIter,
    IterMut,
    Map,
    Filter,
    FilterMap,
    Collect,
    // Option/Result methods
    Unwrap,
    UnwrapOr,
    Expect,
}

impl KnownMethod {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "to_string" => Some(Self::ToString),
            "clone" => Some(Self::Clone),
            "len" => Some(Self::Len),
            "is_empty" => Some(Self::IsEmpty),
            "contains" => Some(Self::Contains),
            "starts_with" => Some(Self::StartsWith),
            "ends_with" => Some(Self::EndsWith),
            "push" => Some(Self::Push),
            "pop" => Some(Self::Pop),
            "clear" => Some(Self::Clear),
            "insert" => Some(Self::Insert),
            "remove" => Some(Self::Remove),
            "iter" => Some(Self::Iter),
            "into_iter" => Some(Self::IntoIter),
            "iter_mut" => Some(Self::IterMut),
            "map" => Some(Self::Map),
            "filter" => Some(Self::Filter),
            "filter_map" => Some(Self::FilterMap),
            "collect" => Some(Self::Collect),
            "unwrap" => Some(Self::Unwrap),
            "unwrap_or" => Some(Self::UnwrapOr),
            "expect" => Some(Self::Expect),
            _ => None,
        }
    }
}

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Gets the inner type of a reference type (dereference)
    pub(crate) fn get_dereferenced_type(
        &self,
        ty: &ResolvedType<'id>,
    ) -> Option<ResolvedType<'id>> {
        match ty {
            ResolvedType::Reference(ref_type) => Some((*ref_type.element_type).clone()),
            ResolvedType::Generic(generic) => {
                // Handle Box<T>, Rc<T>, Arc<T>, etc.
                if SmartPointerType::from_str(&generic.base.name).is_some() {
                    if let Some(crate::semantic::GenericParam::Type(inner)) =
                        generic.params.first()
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
        types: Vec<ResolvedType<'id>>,
    ) -> Option<ResolvedType<'id>> {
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
        a: &ResolvedType<'id>,
        b: &ResolvedType<'id>,
    ) -> ResolvedType<'id> {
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
    ) -> Option<(ResolvedExpressionKind<'id>, ResolvedType<'id>)> {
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

    pub fn resolve_method_return_type(
        &self,
        receiver_type: &ResolvedType<'id>,
        method_name: &str,
    ) -> ResolvedType<'id> {
        let Some(method) = KnownMethod::from_str(method_name) else {
            return ResolvedType::Unknown;
        };

        match method {
            // to_string() always returns String
            KnownMethod::ToString => ResolvedType::Primitive(PrimitiveType::String),

            // clone() returns the same type
            KnownMethod::Clone => receiver_type.clone(),

            // Methods that return number
            KnownMethod::Len => ResolvedType::Primitive(PrimitiveType::Number),

            // Methods that return bool
            KnownMethod::IsEmpty
            | KnownMethod::Contains
            | KnownMethod::StartsWith
            | KnownMethod::EndsWith => ResolvedType::Primitive(PrimitiveType::Bool),

            // Methods that return unit
            KnownMethod::Push
            | KnownMethod::Pop
            | KnownMethod::Clear
            | KnownMethod::Insert
            | KnownMethod::Remove => ResolvedType::Unit,

            // Iterator methods that preserve type
            KnownMethod::Iter
            | KnownMethod::IntoIter
            | KnownMethod::IterMut
            | KnownMethod::Map
            | KnownMethod::Filter
            | KnownMethod::FilterMap => receiver_type.clone(),

            // Collect returns the receiver type (passthrough for iterator chains)
            // The actual type will be determined by type annotations or turbofish
            KnownMethod::Collect => receiver_type.clone(),

            // Option/Result unwrap methods
            KnownMethod::Unwrap | KnownMethod::UnwrapOr | KnownMethod::Expect => {
                // For Option<T>, return T
                if let ResolvedType::Generic(g) = receiver_type
                    && g.base.name == "Option"
                    && let Some(crate::semantic::GenericParam::Type(inner)) = g.params.first()
                {
                    return inner.clone();
                }
                ResolvedType::Unknown
            }
        }
    }

    /// Coerces an expression's type to match a target type when they are compatible
    /// but different (e.g., Number → BigInt). This updates the expression's
    /// `resolved_type` in place, enabling correct code generation.
    ///
    /// For tuple/array expressions, this recursively coerces child elements.
    pub(crate) fn coerce_to_type(
        &self,
        expr: &mut ResolvedExpression<'id>,
        target: &ResolvedType<'id>,
    ) {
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
        {
            if src_elems.len() == target_elems.len() {
                // Coerce inner elements if this is a TupleLiteral
                if let ResolvedExpressionKind::TupleLiteral(elements) = &mut expr.kind {
                    for (elem, target_elem_type) in elements.iter_mut().zip(target_elems.iter()) {
                        self.coerce_to_type(elem, target_elem_type);
                    }
                }
                // Update the expression's type to the target tuple type
                expr.resolved_type = target.clone();
            }
        }
    }

    /// Determines if a type should be updated based on an expected type.
    /// Returns true if the current type has Unknown parameters that the expected type could resolve.
    pub(crate) fn should_update_type(
        &self,
        current: &ResolvedType<'id>,
        expected: &ResolvedType<'id>,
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
}
