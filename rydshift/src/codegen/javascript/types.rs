use crate::codegen::javascript::shim_tracker::{ShimTracker, ShimType};
use crate::registry::{GenericParam, GenericParamDef, ResolvedType};
use crate::semantic;
use std::collections::HashSet;

pub struct TypeCompiler<'a> {
    /// Generic names that should be replaced with `number | bigint | string`
    arithmetic_generics: HashSet<String>,
    /// Associated type names that should be compiled as `this["TypeName"]`
    associated_types: HashSet<String>,
    /// Optional tracker for shim type usage
    shim_tracker: Option<&'a ShimTracker>,
}

impl<'a> TypeCompiler<'a> {
    pub fn new() -> Self {
        Self {
            arithmetic_generics: HashSet::new(),
            associated_types: HashSet::new(),
            shim_tracker: None,
        }
    }

    /// Create a TypeCompiler that substitutes arithmetic-bounded generics with the primitive union
    pub fn with_generics(generics: &[GenericParamDef]) -> Self {
        let arithmetic_generics: HashSet<String> = generics
            .iter()
            .filter(|g| Self::has_arithmetic_bounds(&g.bounds))
            .map(|g| g.name.clone())
            .collect();
        Self {
            arithmetic_generics,
            associated_types: HashSet::new(),
            shim_tracker: None,
        }
    }

    /// Create a TypeCompiler that compiles associated types as `this["TypeName"]`
    pub fn with_associated_types(associated_types: &[String]) -> Self {
        Self {
            arithmetic_generics: HashSet::new(),
            associated_types: associated_types.iter().cloned().collect(),
            shim_tracker: None,
        }
    }

    /// Create a TypeCompiler with shim tracker for tracking Vec/Add usage
    pub fn with_shim_tracker(shim_tracker: &'a ShimTracker) -> Self {
        Self {
            arithmetic_generics: HashSet::new(),
            associated_types: HashSet::new(),
            shim_tracker: Some(shim_tracker),
        }
    }

    /// Create a TypeCompiler with generics and shim tracker
    /// Note: Add-bounded generics are NOT included in arithmetic_generics
    /// since they use runtime delegates instead of type substitution
    pub fn with_generics_and_shim_tracker(
        generics: &[GenericParamDef],
        shim_tracker: &'a ShimTracker,
    ) -> Self {
        let arithmetic_generics: HashSet<String> = generics
            .iter()
            // Only substitute generics with NON-Add arithmetic bounds
            // Add-bounded generics use runtime delegates
            .filter(|g| {
                Self::has_non_add_arithmetic_bounds(&g.bounds) && !Self::has_add_bound(&g.bounds)
            })
            .map(|g| g.name.clone())
            .collect();
        Self {
            arithmetic_generics,
            associated_types: HashSet::new(),
            shim_tracker: Some(shim_tracker),
        }
    }

    /// Check if bounds contain Add trait specifically
    pub fn has_add_bound(bounds: &[ResolvedType]) -> bool {
        bounds.iter().any(|bound| match bound {
            ResolvedType::Named(named) => named.name == "Add",
            ResolvedType::Generic(generic) => generic.base.name == "Add",
            _ => false,
        })
    }

    /// Check if bounds contain non-Add arithmetic traits (Sub, Mul, Div, Rem, Neg)
    fn has_non_add_arithmetic_bounds(bounds: &[ResolvedType]) -> bool {
        bounds.iter().any(|bound| match bound {
            ResolvedType::Named(named) => {
                matches!(named.name.as_str(), "Sub" | "Mul" | "Div" | "Rem" | "Neg")
            }
            ResolvedType::Generic(generic) => {
                matches!(
                    generic.base.name.as_str(),
                    "Sub" | "Mul" | "Div" | "Rem" | "Neg"
                )
            }
            _ => false,
        })
    }

    /// Mark a shim type as used (if tracker is present)
    fn mark_shim_used(&self, shim_type: ShimType) {
        if let Some(tracker) = self.shim_tracker {
            tracker.mark_used(shim_type);
        }
    }

    /// Check if bounds contain arithmetic traits (Add, Sub, Mul, Div, Rem)
    pub fn has_arithmetic_bounds(bounds: &[ResolvedType]) -> bool {
        bounds.iter().any(|bound| match bound {
            ResolvedType::Named(named) => {
                matches!(
                    named.name.as_str(),
                    "Add" | "Sub" | "Mul" | "Div" | "Rem" | "Neg"
                )
            }
            ResolvedType::Generic(generic) => {
                matches!(
                    generic.base.name.as_str(),
                    "Add" | "Sub" | "Mul" | "Div" | "Rem" | "Neg"
                )
            }
            _ => false,
        })
    }

    /// Compile a ResolvedType to a JSDoc type string
    pub fn compile(&self, resolved_type: &ResolvedType) -> String {
        match resolved_type {
            ResolvedType::Primitive(primitive) => self.compile_primitive(primitive),
            ResolvedType::Named(named_type) => self.compile_named_type(named_type),
            ResolvedType::Generic(generic_type) => self.compile_generic_type(generic_type),
            ResolvedType::Tuple(elements) => self.compile_tuple(elements),
            ResolvedType::Unit => "undefined".to_string(),
            ResolvedType::Reference(r) => self.compile(&r.element_type),
            ResolvedType::Array { element_type, .. } => {
                // Fixed-size arrays use Vec<T> for consistency
                self.mark_shim_used(ShimType::Vec);
                let inner_type = self.compile(element_type);
                format!("Vec<{}>", inner_type)
            }
            ResolvedType::Slice(element_type) => {
                // Slices use Slice<T> - immutable borrowed view
                self.mark_shim_used(ShimType::Slice);
                let inner_type = self.compile(element_type);
                format!("Slice<{}>", inner_type)
            }
            ResolvedType::Never => "never".to_string(),
            ResolvedType::Function(func) => self.compile_function_type(func),
            ResolvedType::Unknown => {
                panic!("Codegen encountered ResolvedType::Unknown - this indicates a type resolution failure in semantic analysis")
            }
            ResolvedType::QualifiedAssociatedType {
                generic_name,
                assoc_type_name,
            } => format!("{}[\"{}\"]", generic_name, assoc_type_name),
        }
    }

    fn compile_function_type(&self, func: &crate::registry::FunctionType) -> String {
        let params: Vec<String> = func
            .param_names
            .iter()
            .zip(func.param_types.iter())
            .map(|(name, ty)| format!("{}: {}", name, self.compile(ty)))
            .collect();

        let return_type = self.compile(&func.return_type);
        format!("function({}): {}", params.join(", "), return_type)
    }

    fn compile_primitive(&self, primitive: &crate::registry::PrimitiveType) -> String {
        match primitive {
            crate::registry::PrimitiveType::String => "string".to_string(),
            crate::registry::PrimitiveType::Bool => "boolean".to_string(),
            crate::registry::PrimitiveType::Number => "number".to_string(),
            crate::registry::PrimitiveType::Char => "string".to_string(),
            crate::registry::PrimitiveType::BigInt => "bigint".to_string(),
        }
    }

    fn compile_named_type(&self, named_type: &crate::registry::NamedType) -> String {
        // If this is an arithmetic generic, substitute with the primitive union
        if self.arithmetic_generics.contains(&named_type.name) {
            return "number | bigint | string".to_string();
        }

        // If this is an associated type, compile as `this["TypeName"]`
        if self.associated_types.contains(&named_type.name) {
            return format!("this[\"{}\"]", named_type.name);
        }

        named_type.name.clone()
    }

    fn extract_type<'p>(&self, param: &'p GenericParam) -> Option<&'p ResolvedType> {
        match param {
            GenericParam::Type(t) => Some(t),
            _ => None,
        }
    }

    fn compile_generic_type(&self, generic_type: &crate::registry::GenericType) -> String {
        match generic_type.base.name.as_str() {
            // Option<T> -> T | null
            "Option" => {
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|p| self.extract_type(p))
                {
                    let inner_type = self.compile(inner);
                    return format!("{} | null", inner_type);
                }
                "unknown".to_string()
            }
            // Vec<T> -> Vec<T> (shim class)
            "Vec" => {
                self.mark_shim_used(ShimType::Vec);
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|p| self.extract_type(p))
                {
                    let inner_type = self.compile(inner);
                    return format!("Vec<{}>", inner_type);
                }
                "Vec<unknown>".to_string()
            }
            // VecDeque<T> -> VecDeque<T> (shim class)
            "VecDeque" => {
                self.mark_shim_used(ShimType::VecDeque);
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|p| self.extract_type(p))
                {
                    let inner_type = self.compile(inner);
                    return format!("VecDeque<{}>", inner_type);
                }
                "VecDeque<unknown>".to_string()
            }
            // LinkedList<T> -> LinkedList<T> (shim class)
            "LinkedList" => {
                self.mark_shim_used(ShimType::LinkedList);
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|p| self.extract_type(p))
                {
                    let inner_type = self.compile(inner);
                    return format!("LinkedList<{}>", inner_type);
                }
                "LinkedList<unknown>".to_string()
            }
            // BinaryHeap<T> -> BinaryHeap<T> (shim class)
            "BinaryHeap" => {
                self.mark_shim_used(ShimType::BinaryHeap);
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|p| self.extract_type(p))
                {
                    let inner_type = self.compile(inner);
                    return format!("BinaryHeap<{}>", inner_type);
                }
                "BinaryHeap<unknown>".to_string()
            }
            // Result<T, E> -> { ok: true, value: T } | { ok: false, error: E }
            "Result" => {
                let mut params_iter = generic_type.params.iter();
                let ok_type = params_iter.next().and_then(|p| self.extract_type(p));
                let err_type = params_iter.next().and_then(|p| self.extract_type(p));

                match (ok_type, err_type) {
                    (Some(ok), Some(err)) => {
                        let ok_compiled = self.compile(ok);
                        let err_compiled = self.compile(err);
                        format!(
                            "{{ ok: true, value: {} }} | {{ ok: false, error: {} }}",
                            ok_compiled, err_compiled
                        )
                    }
                    (Some(ok), None) => self.compile(ok),
                    _ => "unknown".to_string(),
                }
            }
            // Box<T>, Rc<T>, Arc<T>, RefCell<T>, Cell<T>, Mutex<T>, RwLock<T> -> T (transparent)
            "Box" | "Rc" | "Arc" | "RefCell" | "Cell" | "Mutex" | "RwLock" => {
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|p| self.extract_type(p))
                {
                    return self.compile(inner);
                }
                "unknown".to_string()
            }
            // HashMap<K, V> -> HashMap<K, V> (shim class)
            "HashMap" => {
                self.mark_shim_used(ShimType::HashMap);
                let mut params_iter = generic_type.params.iter();
                let key_type = params_iter.next().and_then(|p| self.extract_type(p));
                let value_type = params_iter.next().and_then(|p| self.extract_type(p));

                match (key_type, value_type) {
                    (Some(k), Some(v)) => {
                        format!("HashMap<{}, {}>", self.compile(k), self.compile(v))
                    }
                    _ => "unknown".to_string(),
                }
            }
            // BTreeMap<K, V> -> BTreeMap<K, V> (shim class)
            "BTreeMap" => {
                self.mark_shim_used(ShimType::BTreeMap);
                let mut params_iter = generic_type.params.iter();
                let key_type = params_iter.next().and_then(|p| self.extract_type(p));
                let value_type = params_iter.next().and_then(|p| self.extract_type(p));

                match (key_type, value_type) {
                    (Some(k), Some(v)) => {
                        format!("BTreeMap<{}, {}>", self.compile(k), self.compile(v))
                    }
                    _ => "unknown".to_string(),
                }
            }
            // HashSet<T> -> HashSet<T> (shim class)
            "HashSet" => {
                self.mark_shim_used(ShimType::HashSet);
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|p| self.extract_type(p))
                {
                    return format!("HashSet<{}>", self.compile(inner));
                }
                "unknown".to_string()
            }
            // BTreeSet<T> -> BTreeSet<T> (shim class)
            "BTreeSet" => {
                self.mark_shim_used(ShimType::BTreeSet);
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|p| self.extract_type(p))
                {
                    return format!("BTreeSet<{}>", self.compile(inner));
                }
                "unknown".to_string()
            }
            // Cow<T> -> T (transparent for JsCodegen purposes)
            "Cow" => {
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|p| self.extract_type(p))
                {
                    return self.compile(inner);
                }
                "unknown".to_string()
            }
            // PhantomData<T> -> T (extract the inner type parameter)
            "PhantomData" => {
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|p| self.extract_type(p))
                {
                    return self.compile(inner);
                }
                "never".to_string()
            }
            // Formatter (from fmt::Formatter) -> any
            "Formatter" => "unknown".to_string(),
            // Instant -> number (timestamp)
            "Instant" => "number".to_string(),
            // SystemTime -> Date
            "SystemTime" => "Date".to_string(),
            // Duration -> number (milliseconds)
            "Duration" => "number".to_string(),
            // Default: keep as generic type reference
            _ => {
                let params: Vec<String> = generic_type
                    .params
                    .iter()
                    .filter_map(|p| self.extract_type(p).map(|t| self.compile(t)))
                    .collect();

                if params.is_empty() {
                    generic_type.base.name.clone()
                } else {
                    format!("{}<{}>", generic_type.base.name, params.join(", "))
                }
            }
        }
    }

    fn compile_tuple(&self, elements: &[ResolvedType]) -> String {
        let elem_types: Vec<String> = elements.iter().map(|el| self.compile(el)).collect();
        format!("[{}]", elem_types.join(", "))
    }

    /// Compile trait bounds to a JSDoc constraint string
    /// Returns None if no meaningful constraint can be derived
    pub fn compile_trait_bounds(&self, bounds: &[ResolvedType]) -> Option<String> {
        // Check for arithmetic traits
        let has_arithmetic_trait = bounds.iter().any(|bound| match bound {
            ResolvedType::Named(named) => {
                matches!(
                    named.name.as_str(),
                    "Add" | "Sub" | "Mul" | "Div" | "Rem" | "Neg"
                )
            }
            ResolvedType::Generic(generic) => {
                matches!(
                    generic.base.name.as_str(),
                    "Add" | "Sub" | "Mul" | "Div" | "Rem" | "Neg"
                )
            }
            _ => false,
        });

        if has_arithmetic_trait {
            return Some("number | bigint | string".to_string());
        }

        // Check for user-defined traits
        let user_traits: Vec<&str> = bounds
            .iter()
            .filter_map(|bound| match bound {
                ResolvedType::Named(named) => {
                    // Skip standard library traits
                    if matches!(
                        named.name.as_str(),
                        "Clone"
                            | "Copy"
                            | "Debug"
                            | "Display"
                            | "Default"
                            | "PartialEq"
                            | "Eq"
                            | "PartialOrd"
                            | "Ord"
                            | "Hash"
                            | "Send"
                            | "Sync"
                            | "Sized"
                            | "Unpin"
                            | "Iterator"
                            | "IntoIterator"
                            | "Index"
                            | "IndexMut"
                            | "Deref"
                            | "DerefMut"
                            | "Drop"
                            | "From"
                            | "Into"
                            | "TryFrom"
                            | "TryInto"
                            | "AsRef"
                            | "AsMut"
                            | "Borrow"
                            | "BorrowMut"
                            | "ToOwned"
                    ) {
                        None
                    } else {
                        Some(named.name.as_str())
                    }
                }
                _ => None,
            })
            .collect();

        if !user_traits.is_empty() {
            if user_traits.len() == 1 {
                return Some(user_traits[0].to_string());
            } else {
                // Multiple traits: use intersection
                return Some(user_traits.join(" & "));
            }
        }

        None
    }
}
