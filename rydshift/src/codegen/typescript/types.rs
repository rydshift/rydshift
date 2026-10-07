use crate::codegen::typescript::shim_tracker::{ShimTracker, ShimType};
use crate::registry::{GenericParam, GenericParamDef, ResolvedType};
use oxc_allocator::{Allocator, ArenaVec, GetAllocator};
use oxc_ast::ast::{
    BindingPattern, FormalParameter, FormalParameterKind, FormalParameters, Ident, PropertyKey,
    Str, TSLiteral, TSSignature, TSTupleElement, TSType, TSTypeAnnotation, TSTypeName,
    TSTypeParameterInstantiation,
};
use oxc_ast::builder::{AstBuilder, GetAstBuilder};
use oxc_span::SPAN;
use std::collections::HashSet;

pub struct TypeCompiler<'s, 'a> {
    ast: AstBuilder<'a>,
    /// Generic names that should be replaced with `number | bigint | string`
    arithmetic_generics: HashSet<String>,
    /// Associated type names that should be compiled as `this["TypeName"]`
    associated_types: HashSet<String>,
    /// Optional tracker for shim type usage
    shim_tracker: Option<&'s ShimTracker>,
}

impl<'s, 'a> GetAstBuilder<'a> for TypeCompiler<'s, 'a> {
    type Builder = AstBuilder<'a>;

    fn builder(&self) -> &AstBuilder<'a> {
        &self.ast
    }
}

impl<'s, 'a> GetAllocator<'a> for TypeCompiler<'s, 'a> {
    fn allocator(&self) -> &'a Allocator {
        self.ast.allocator()
    }
}

impl<'s, 'a> TypeCompiler<'s, 'a> {
    pub fn new(allocator: &'a Allocator) -> Self {
        Self {
            ast: AstBuilder::new(allocator),
            arithmetic_generics: HashSet::new(),
            associated_types: HashSet::new(),
            shim_tracker: None,
        }
    }

    /// Create a TypeCompiler that compiles associated types as `this["TypeName"]`
    pub fn with_associated_types(allocator: &'a Allocator, associated_types: &[String]) -> Self {
        Self {
            ast: AstBuilder::new(allocator),
            arithmetic_generics: HashSet::new(),
            associated_types: associated_types.iter().cloned().collect(),
            shim_tracker: None,
        }
    }

    /// Create a TypeCompiler with shim tracker for tracking Vec/Add usage
    pub fn with_shim_tracker(allocator: &'a Allocator, shim_tracker: &'s ShimTracker) -> Self {
        Self {
            ast: AstBuilder::new(allocator),
            arithmetic_generics: HashSet::new(),
            associated_types: HashSet::new(),
            shim_tracker: Some(shim_tracker),
        }
    }

    /// Create a TypeCompiler with generics and shim tracker
    /// Note: Add-bounded generics are NOT included in arithmetic_generics
    /// since they use runtime delegates instead of type substitution
    pub fn with_generics_and_shim_tracker(
        allocator: &'a Allocator,
        generics: &[GenericParamDef],
        shim_tracker: &'s ShimTracker,
    ) -> Self {
        let arithmetic_generics: HashSet<String> = generics
            .iter()
            // Only substitute generics with NON-Add arithmetic bounds
            // Add-bounded generics use runtime delegates
            .filter(|generic| {
                Self::has_non_add_arithmetic_bounds(&generic.bounds)
                    && !Self::has_add_bound(&generic.bounds)
            })
            .map(|generic| generic.name.clone())
            .collect();
        Self {
            ast: AstBuilder::new(allocator),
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

    /// Returns the primitive union type: number | bigint | string
    fn primitive_union(&self) -> TSType<'a> {
        TSType::new_ts_union_type(
            SPAN,
            [
                TSType::new_ts_number_keyword(SPAN, self),
                TSType::new_ts_big_int_keyword(SPAN, self),
                TSType::new_ts_string_keyword(SPAN, self),
            ],
            self,
        )
    }

    #[track_caller]
    pub fn compile(&self, resolved_type: &ResolvedType) -> TSType<'a> {
        match resolved_type {
            ResolvedType::Primitive(primitive) => self.compile_primitive(primitive),
            ResolvedType::Named(named_type) => self.compile_named_type(named_type),
            ResolvedType::Generic(generic_type) => self.compile_generic_type(generic_type),
            ResolvedType::Tuple(elements) => self.compile_tuple(elements),
            ResolvedType::Unit => self.compile_unit(),
            ResolvedType::Reference(reference) => self.compile(&reference.element_type),
            ResolvedType::Array { element_type, .. } => {
                // Fixed-size arrays use Vec<T> for consistency
                self.mark_shim_used(ShimType::Vec);
                let inner_type = self.compile(element_type);
                self.make_ts_type_ref("Vec", vec![inner_type])
            }
            ResolvedType::Slice(element_type) => {
                // Slices use Slice<T> - immutable borrowed view
                self.mark_shim_used(ShimType::Slice);
                let inner_type = self.compile(element_type);
                self.make_ts_type_ref("Slice", vec![inner_type])
            }
            ResolvedType::Never => TSType::new_ts_never_keyword(SPAN, self),
            ResolvedType::Function(func) => self.compile_function_type(func),
            ResolvedType::Unknown => {
                let caller = std::panic::Location::caller();
                panic!(
                    "Codegen encountered ResolvedType::Unknown at {caller}: a type was not resolved during semantic analysis. \
                     Run with RUST_BACKTRACE=1 to see the full call stack."
                )
            }
            ResolvedType::QualifiedAssociatedType {
                generic_name,
                assoc_type_name,
            } => self.compile_qualified_associated_type(generic_name, assoc_type_name),
        }
    }

    /// Compile a qualified associated type like `C::Item` to `C["Item"]`
    fn compile_qualified_associated_type(
        &self,
        generic_name: &str,
        assoc_type_name: &str,
    ) -> TSType<'a> {
        TSType::new_ts_indexed_access_type(
            SPAN,
            self.make_ts_type_ref(generic_name, Vec::new()),
            TSType::new_ts_literal_type(
                SPAN,
                TSLiteral::new_string_literal(
                    SPAN,
                    Str::from_str_in(assoc_type_name, self),
                    None,
                    self,
                ),
                self,
            ),
            self,
        )
    }

    fn compile_function_type(&self, function: &crate::registry::FunctionType) -> TSType<'a> {
        let params = function
            .param_names
            .iter()
            .zip(function.param_types.iter())
            .map(|(name, ty)| {
                FormalParameter::new(
                    SPAN,
                    [],
                    BindingPattern::new_binding_identifier(
                        SPAN,
                        Ident::from_str_in(name, self),
                        self,
                    ),
                    Some(TSTypeAnnotation::boxed(SPAN, self.compile(ty), self)),
                    None,
                    false,
                    None,
                    false,
                    false,
                    self,
                )
            })
            .collect::<Vec<_>>();

        TSType::new_ts_function_type(
            SPAN,
            None,
            None,
            FormalParameters::boxed(
                SPAN,
                FormalParameterKind::Signature,
                ArenaVec::from_iter_in(params, self),
                None,
                self,
            ),
            TSTypeAnnotation::boxed(SPAN, self.compile(&function.return_type), self),
            self,
        )
    }

    fn compile_any(&self) -> TSType<'a> {
        TSType::new_ts_unknown_keyword(SPAN, self)
    }

    fn compile_primitive(&self, primitive: &crate::registry::PrimitiveType) -> TSType<'a> {
        match primitive {
            crate::registry::PrimitiveType::String | crate::registry::PrimitiveType::Char => {
                TSType::new_ts_string_keyword(SPAN, self)
            }
            crate::registry::PrimitiveType::Bool => TSType::new_ts_boolean_keyword(SPAN, self),
            crate::registry::PrimitiveType::Number => TSType::new_ts_number_keyword(SPAN, self),
            crate::registry::PrimitiveType::BigInt => TSType::new_ts_big_int_keyword(SPAN, self),
        }
    }

    fn compile_named_type(&self, named_type: &crate::registry::NamedType) -> TSType<'a> {
        // If this is an arithmetic generic, substitute with the primitive union
        if self.arithmetic_generics.contains(&named_type.name) {
            return self.primitive_union();
        }

        // If this is an associated type, compile as `this["TypeName"]`
        if self.associated_types.contains(&named_type.name) {
            return TSType::new_ts_indexed_access_type(
                SPAN,
                TSType::new_ts_this_type(SPAN, self),
                TSType::new_ts_literal_type(
                    SPAN,
                    TSLiteral::new_string_literal(
                        SPAN,
                        Str::from_str_in(&named_type.name, self),
                        None,
                        self,
                    ),
                    self,
                ),
                self,
            );
        }

        self.make_ts_type_ref(&named_type.name, Vec::new())
    }

    fn extract_type<'p>(&self, param: &'p GenericParam) -> Option<&'p ResolvedType> {
        match param {
            GenericParam::Type(param_type) => Some(param_type),
            _ => None,
        }
    }

    fn compile_generic_type(&self, generic_type: &crate::registry::GenericType) -> TSType<'a> {
        match generic_type.base.name.as_str() {
            // Option<T> -> T | null
            "Option" => {
                self.mark_shim_used(ShimType::Option);
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|param| self.extract_type(param))
                {
                    let inner_type = self.compile(inner);
                    return TSType::new_ts_union_type(
                        SPAN,
                        [inner_type, TSType::new_ts_null_keyword(SPAN, self)],
                        self,
                    );
                }
                self.compile_any()
            }
            // Vec<T> -> Vec<T> (shim class)
            "Vec" => {
                self.mark_shim_used(ShimType::Vec);
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|param| self.extract_type(param))
                {
                    let inner_type = self.compile(inner);
                    return self.make_ts_type_ref("Vec", vec![inner_type]);
                }
                self.make_ts_type_ref("Vec", vec![self.compile_any()])
            }
            // VecDeque<T> -> VecDeque<T> (shim class)
            "VecDeque" => {
                self.mark_shim_used(ShimType::VecDeque);
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|param| self.extract_type(param))
                {
                    let inner_type = self.compile(inner);
                    return self.make_ts_type_ref("VecDeque", vec![inner_type]);
                }
                self.make_ts_type_ref("VecDeque", vec![self.compile_any()])
            }
            // LinkedList<T> -> LinkedList<T> (shim class)
            "LinkedList" => {
                self.mark_shim_used(ShimType::LinkedList);
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|param| self.extract_type(param))
                {
                    let inner_type = self.compile(inner);
                    return self.make_ts_type_ref("LinkedList", vec![inner_type]);
                }
                self.make_ts_type_ref("LinkedList", vec![self.compile_any()])
            }
            // BinaryHeap<T> -> BinaryHeap<T> (shim class)
            "BinaryHeap" => {
                self.mark_shim_used(ShimType::BinaryHeap);
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|param| self.extract_type(param))
                {
                    let inner_type = self.compile(inner);
                    return self.make_ts_type_ref("BinaryHeap", vec![inner_type]);
                }
                self.make_ts_type_ref("BinaryHeap", vec![self.compile_any()])
            }
            // Result<T, E> -> { ok: T } | { err: E } (discriminated union)
            "Result" => {
                self.mark_shim_used(ShimType::Result);
                let mut params_iter = generic_type.params.iter();
                let ok_type = params_iter
                    .next()
                    .and_then(|param| self.extract_type(param));
                let err_type = params_iter
                    .next()
                    .and_then(|param| self.extract_type(param));

                match (ok_type, err_type) {
                    (Some(ok), Some(err)) => {
                        // Create discriminated union: { ok: true, value: T } | { ok: false, error: E }
                        let ok_variant = self.make_result_variant(true, self.compile(ok));
                        let err_variant = self.make_result_variant(false, self.compile(err));
                        TSType::new_ts_union_type(SPAN, [ok_variant, err_variant], self)
                    }
                    (Some(ok), None) => self.compile(ok),
                    _ => self.compile_any(),
                }
            }
            // Box<T>, Rc<T>, Arc<T>, RefCell<T>, Cell<T>, Mutex<T>, RwLock<T> -> T (transparent)
            "Box" | "Rc" | "Arc" | "RefCell" | "Cell" | "Mutex" | "RwLock" => {
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|param| self.extract_type(param))
                {
                    return self.compile(inner);
                }
                self.compile_any()
            }
            // HashMap<K, V> -> HashMap<K, V> (shim class)
            "HashMap" => {
                self.mark_shim_used(ShimType::HashMap);
                let mut params_iter = generic_type.params.iter();
                let key_type = params_iter
                    .next()
                    .and_then(|param| self.extract_type(param));
                let value_type = params_iter
                    .next()
                    .and_then(|param| self.extract_type(param));

                match (key_type, value_type) {
                    (Some(key), Some(value)) => self
                        .make_ts_type_ref("HashMap", vec![self.compile(key), self.compile(value)]),
                    _ => self.compile_any(),
                }
            }
            // BTreeMap<K, V> -> BTreeMap<K, V> (shim class)
            "BTreeMap" => {
                self.mark_shim_used(ShimType::BTreeMap);
                let mut params_iter = generic_type.params.iter();
                let key_type = params_iter
                    .next()
                    .and_then(|param| self.extract_type(param));
                let value_type = params_iter
                    .next()
                    .and_then(|param| self.extract_type(param));

                match (key_type, value_type) {
                    (Some(key), Some(value)) => self
                        .make_ts_type_ref("BTreeMap", vec![self.compile(key), self.compile(value)]),
                    _ => self.compile_any(),
                }
            }
            // HashSet<T> -> HashSet<T> (shim class)
            "HashSet" => {
                self.mark_shim_used(ShimType::HashSet);
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|param| self.extract_type(param))
                {
                    return self.make_ts_type_ref("HashSet", vec![self.compile(inner)]);
                }
                self.compile_any()
            }
            // BTreeSet<T> -> BTreeSet<T> (shim class)
            "BTreeSet" => {
                self.mark_shim_used(ShimType::BTreeSet);
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|param| self.extract_type(param))
                {
                    return self.make_ts_type_ref("BTreeSet", vec![self.compile(inner)]);
                }
                self.compile_any()
            }
            // Cow<T> -> T (transparent for TsCodegen purposes)
            "Cow" => {
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|param| self.extract_type(param))
                {
                    return self.compile(inner);
                }
                self.compile_any()
            }
            // PhantomData<T> -> T (extract the inner type parameter)
            "PhantomData" => {
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|param| self.extract_type(param))
                {
                    return self.compile(inner);
                }
                // Fallback if no type parameter
                TSType::new_ts_never_keyword(SPAN, self)
            }
            // Formatter (from fmt::Formatter) -> any (used in Display trait, just pass through)
            "Formatter" => self.compile_any(),
            // Instant -> number (timestamp)
            "Instant" => TSType::new_ts_number_keyword(SPAN, self),
            // SystemTime -> Date
            "SystemTime" => self.make_ts_type_ref("Date", Vec::new()),
            // Duration -> number (milliseconds)
            "Duration" => TSType::new_ts_number_keyword(SPAN, self),
            // Default: keep as generic type reference
            _ => {
                let params = generic_type
                    .params
                    .iter()
                    .filter_map(|param| {
                        self.extract_type(param)
                            .map(|param_type| self.compile(param_type))
                    })
                    .collect();

                self.make_ts_type_ref(&generic_type.base.name, params)
            }
        }
    }

    /// Helper to create a Result variant type: { ok: true/false, value/error: T }
    fn make_result_variant(&self, is_ok: bool, inner_type: TSType<'a>) -> TSType<'a> {
        let (tag_value, field_name) = if is_ok {
            (true, "value")
        } else {
            (false, "error")
        };

        let ok_property = TSSignature::new_ts_property_signature(
            SPAN,
            false,
            false,
            true,
            PropertyKey::new_static_identifier(SPAN, "ok", self),
            Some(TSTypeAnnotation::boxed(
                SPAN,
                TSType::new_ts_literal_type(
                    SPAN,
                    TSLiteral::new_boolean_literal(SPAN, tag_value, self),
                    self,
                ),
                self,
            )),
            self,
        );

        let value_property = TSSignature::new_ts_property_signature(
            SPAN,
            false,
            false,
            false,
            PropertyKey::new_static_identifier(SPAN, field_name, self),
            Some(TSTypeAnnotation::boxed(SPAN, inner_type, self)),
            self,
        );

        TSType::new_ts_type_literal(SPAN, [ok_property, value_property], self)
    }

    /// Helper to create a TypeScript type reference with parameters
    fn make_ts_type_ref(&self, name: &str, params: Vec<TSType<'a>>) -> TSType<'a> {
        let type_params = if params.is_empty() {
            None
        } else {
            Some(TSTypeParameterInstantiation::boxed(
                SPAN,
                ArenaVec::from_iter_in(params, self),
                self,
            ))
        };

        TSType::new_ts_type_reference(
            SPAN,
            TSTypeName::new_identifier_reference(SPAN, Ident::from_str_in(name, self), self),
            type_params,
            self,
        )
    }

    fn compile_tuple(&self, elements: &[ResolvedType]) -> TSType<'a> {
        let elem_types = elements
            .iter()
            .map(|element| TSTupleElement::from(self.compile(element)))
            .collect::<Vec<_>>();

        TSType::new_ts_tuple_type(SPAN, ArenaVec::from_iter_in(elem_types, self), self)
    }

    fn compile_unit(&self) -> TSType<'a> {
        TSType::new_ts_undefined_keyword(SPAN, self)
    }

    /// Compile a list of trait bounds to a TypeScript constraint type.
    /// Returns None if no meaningful constraint can be derived.
    pub fn compile_trait_bounds(&self, bounds: &[ResolvedType]) -> Option<TSType<'a>> {
        // Map Rust trait bounds to TypeScript types
        // For arithmetic traits (Add, Sub, Mul, Div), constrain to number | bigint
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
            // number | bigint | string
            return Some(self.primitive_union());
        }

        // Check for user-defined traits that we've compiled to interfaces
        // These should generate `extends TraitName` constraints
        let user_traits: Vec<&str> = bounds
            .iter()
            .filter_map(|bound| match bound {
                ResolvedType::Named(named) => {
                    // Skip standard library traits that don't have TS equivalents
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
            // Generate extends constraint for user-defined traits
            if user_traits.len() == 1 {
                if let Some(trait_name) = user_traits.first() {
                    return Some(self.make_ts_type_ref(trait_name, Vec::new()));
                }
            } else {
                // Multiple traits: use intersection type
                let types = user_traits
                    .iter()
                    .map(|name| self.make_ts_type_ref(name, Vec::new()))
                    .collect::<Vec<_>>();
                return Some(TSType::new_ts_intersection_type(
                    SPAN,
                    ArenaVec::from_iter_in(types, self),
                    self,
                ));
            }
        }

        // Other traits like Clone, Copy, Debug, Display, etc. don't have TS equivalents
        // so we don't emit a constraint
        None
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::{
        FunctionType, GenericParam, GenericType, NamedType, PrimitiveType, ReferenceType, SymbolId,
    };

    fn test_allocator() -> &'static Allocator {
        Box::leak(Box::default())
    }

    // Helper to create a NamedType
    fn make_named(name: &str) -> ResolvedType {
        ResolvedType::Named(NamedType {
            name: name.to_string(),
            id: SymbolId::stdlib_placeholder(),
            module: crate::registry::ModuleId(0),
        })
    }

    // Helper to create a GenericType
    fn make_generic(name: &str, params: Vec<ResolvedType>) -> ResolvedType {
        ResolvedType::Generic(GenericType {
            base: Box::new(NamedType {
                name: name.to_string(),
                id: SymbolId::stdlib_placeholder(),
                module: crate::registry::ModuleId(0),
            }),
            params: params.into_iter().map(GenericParam::Type).collect(),
        })
    }

    // Helper to check if a TSType is a type reference with a specific name
    fn is_type_ref(ts_type: &TSType<'_>, expected_name: &str) -> bool {
        if let TSType::TSTypeReference(type_ref) = ts_type
            && let TSTypeName::IdentifierReference(identifier) = &type_ref.type_name
        {
            return identifier.name.as_str() == expected_name;
        }

        false
    }

    // Helper to check if a TSType is a union type with the expected number of members
    fn is_union_type(ts_type: &TSType<'_>, expected_count: usize) -> bool {
        matches!(
            ts_type,
            TSType::TSUnionType(union)
            if union.types.len() == expected_count
        )
    }

    // ------------------------------------------------------------------------
    // Constructor Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_type_compiler_new() {
        let compiler = TypeCompiler::new(test_allocator());
        assert!(compiler.arithmetic_generics.is_empty());
        assert!(compiler.associated_types.is_empty());
        assert!(compiler.shim_tracker.is_none());
    }

    #[test]
    fn test_type_compiler_with_associated_types() {
        let compiler = TypeCompiler::with_associated_types(
            test_allocator(),
            &["Item".to_string(), "Output".to_string()],
        );
        assert!(compiler.associated_types.contains("Item"));
        assert!(compiler.associated_types.contains("Output"));
        assert!(!compiler.associated_types.contains("Other"));
    }

    #[test]
    fn test_type_compiler_with_shim_tracker() {
        let tracker = ShimTracker::new();
        let compiler = TypeCompiler::with_shim_tracker(test_allocator(), &tracker);
        assert!(compiler.shim_tracker.is_some());
    }

    // ------------------------------------------------------------------------
    // Bound Detection Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_has_add_bound_true() {
        let bounds = vec![make_named("Add")];
        assert!(TypeCompiler::has_add_bound(&bounds));
    }

    #[test]
    fn test_has_add_bound_false() {
        let bounds = vec![make_named("Clone"), make_named("Debug")];
        assert!(!TypeCompiler::has_add_bound(&bounds));
    }

    #[test]
    fn test_has_add_bound_generic() {
        let bounds = vec![make_generic("Add", vec![make_named("T")])];
        assert!(TypeCompiler::has_add_bound(&bounds));
    }

    #[test]
    fn test_has_arithmetic_bounds_all() {
        // Test all arithmetic traits
        for trait_name in ["Add", "Sub", "Mul", "Div", "Rem", "Neg"] {
            let bounds = vec![make_named(trait_name)];
            assert!(
                TypeCompiler::has_arithmetic_bounds(&bounds),
                "{} should be recognized as arithmetic bound",
                trait_name
            );
        }
    }

    #[test]
    fn test_has_arithmetic_bounds_false() {
        let bounds = vec![make_named("Clone"), make_named("Copy")];
        assert!(!TypeCompiler::has_arithmetic_bounds(&bounds));
    }

    #[test]
    fn test_has_arithmetic_bounds_empty() {
        let bounds: Vec<ResolvedType> = vec![];
        assert!(!TypeCompiler::has_arithmetic_bounds(&bounds));
    }

    // ------------------------------------------------------------------------
    // Primitive Type Compilation Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_compile_primitive_string() {
        let compiler = TypeCompiler::new(test_allocator());
        let result = compiler.compile(&ResolvedType::Primitive(PrimitiveType::String));
        assert!(matches!(&result, TSType::TSStringKeyword(_)));
    }

    #[test]
    fn test_compile_primitive_bool() {
        let compiler = TypeCompiler::new(test_allocator());
        let result = compiler.compile(&ResolvedType::Primitive(PrimitiveType::Bool));
        assert!(matches!(&result, TSType::TSBooleanKeyword(_)));
    }

    #[test]
    fn test_compile_primitive_number() {
        let compiler = TypeCompiler::new(test_allocator());
        let result = compiler.compile(&ResolvedType::Primitive(PrimitiveType::Number));
        assert!(matches!(&result, TSType::TSNumberKeyword(_)));
    }

    #[test]
    fn test_compile_primitive_char() {
        let compiler = TypeCompiler::new(test_allocator());
        let result = compiler.compile(&ResolvedType::Primitive(PrimitiveType::Char));
        // Char compiles to string in TypeScript
        assert!(matches!(&result, TSType::TSStringKeyword(_)));
    }

    #[test]
    fn test_compile_primitive_bigint() {
        let compiler = TypeCompiler::new(test_allocator());
        let result = compiler.compile(&ResolvedType::Primitive(PrimitiveType::BigInt));
        assert!(matches!(&result, TSType::TSBigIntKeyword(_)));
    }

    // ------------------------------------------------------------------------
    // Special Type Compilation Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_compile_unit() {
        let compiler = TypeCompiler::new(test_allocator());
        let result = compiler.compile(&ResolvedType::Unit);
        assert!(matches!(&result, TSType::TSUndefinedKeyword(_)));
    }

    #[test]
    fn test_compile_never() {
        let compiler = TypeCompiler::new(test_allocator());
        let result = compiler.compile(&ResolvedType::Never);
        assert!(matches!(&result, TSType::TSNeverKeyword(_)));
    }

    #[test]
    fn test_compile_tuple_empty() {
        let compiler = TypeCompiler::new(test_allocator());
        let result = compiler.compile(&ResolvedType::Tuple(vec![]));
        if let TSType::TSTupleType(tuple) = result {
            assert!(tuple.element_types.is_empty());
        } else {
            panic!("Expected TsTupleType");
        }
    }

    #[test]
    fn test_compile_tuple_with_elements() {
        let compiler = TypeCompiler::new(test_allocator());
        let result = compiler.compile(&ResolvedType::Tuple(vec![
            ResolvedType::Primitive(PrimitiveType::Number),
            ResolvedType::Primitive(PrimitiveType::String),
        ]));
        if let TSType::TSTupleType(tuple) = result {
            assert_eq!(tuple.element_types.len(), 2);
        } else {
            panic!("Expected TsTupleType");
        }
    }

    // ------------------------------------------------------------------------
    // Named Type Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_compile_named_type_simple() {
        let compiler = TypeCompiler::new(test_allocator());
        let result = compiler.compile(&make_named("MyStruct"));
        assert!(is_type_ref(&result, "MyStruct"));
    }

    #[test]
    fn test_compile_named_type_associated_type() {
        let compiler = TypeCompiler::with_associated_types(test_allocator(), &["Item".to_string()]);
        let result = compiler.compile(&make_named("Item"));
        // Should compile to this["Item"]
        assert!(matches!(result, TSType::TSIndexedAccessType(_)));
    }

    // ------------------------------------------------------------------------
    // Generic Type Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_compile_option_some() {
        let tracker = ShimTracker::new();
        let compiler = TypeCompiler::with_shim_tracker(test_allocator(), &tracker);
        let inner = ResolvedType::Primitive(PrimitiveType::Number);
        let result = compiler.compile(&make_generic("Option", vec![inner]));
        // Option<T> compiles to T | null (union of 2)
        assert!(is_union_type(&result, 2));
        assert!(tracker.get_used_types().contains(&"Option"));
    }

    #[test]
    fn test_compile_vec() {
        let tracker = ShimTracker::new();
        let compiler = TypeCompiler::with_shim_tracker(test_allocator(), &tracker);
        let inner = ResolvedType::Primitive(PrimitiveType::Number);
        let result = compiler.compile(&make_generic("Vec", vec![inner]));
        assert!(is_type_ref(&result, "Vec"));
        assert!(tracker.get_used_types().contains(&"Vec"));
    }

    #[test]
    fn test_compile_hashmap() {
        let tracker = ShimTracker::new();
        let compiler = TypeCompiler::with_shim_tracker(test_allocator(), &tracker);
        let key = ResolvedType::Primitive(PrimitiveType::String);
        let value = ResolvedType::Primitive(PrimitiveType::Number);
        let result = compiler.compile(&make_generic("HashMap", vec![key, value]));
        assert!(is_type_ref(&result, "HashMap"));
        assert!(tracker.get_used_types().contains(&"HashMap"));
    }

    #[test]
    fn test_compile_hashset() {
        let tracker = ShimTracker::new();
        let compiler = TypeCompiler::with_shim_tracker(test_allocator(), &tracker);
        let inner = ResolvedType::Primitive(PrimitiveType::String);
        let result = compiler.compile(&make_generic("HashSet", vec![inner]));
        assert!(is_type_ref(&result, "HashSet"));
        assert!(tracker.get_used_types().contains(&"HashSet"));
    }

    #[test]
    fn test_compile_result() {
        let tracker = ShimTracker::new();
        let compiler = TypeCompiler::with_shim_tracker(test_allocator(), &tracker);
        let ok = ResolvedType::Primitive(PrimitiveType::Number);
        let err = ResolvedType::Primitive(PrimitiveType::String);
        let result = compiler.compile(&make_generic("Result", vec![ok, err]));
        // Result<T, E> compiles to discriminated union
        assert!(is_union_type(&result, 2));
        assert!(tracker.get_used_types().contains(&"Result"));
    }

    #[test]
    fn test_compile_box_transparent() {
        let compiler = TypeCompiler::new(test_allocator());
        let inner = ResolvedType::Primitive(PrimitiveType::Number);
        let result = compiler.compile(&make_generic("Box", vec![inner]));
        // Box<T> is transparent, compiles to T
        assert!(matches!(&result, TSType::TSNumberKeyword(_)));
    }

    #[test]
    fn test_compile_rc_transparent() {
        let compiler = TypeCompiler::new(test_allocator());
        let inner = ResolvedType::Primitive(PrimitiveType::String);
        let result = compiler.compile(&make_generic("Rc", vec![inner]));
        // Rc<T> is transparent
        assert!(matches!(&result, TSType::TSStringKeyword(_)));
    }

    #[test]
    fn test_compile_arc_transparent() {
        let compiler = TypeCompiler::new(test_allocator());
        let inner = make_named("MyStruct");
        let result = compiler.compile(&make_generic("Arc", vec![inner]));
        // Arc<T> is transparent
        assert!(is_type_ref(&result, "MyStruct"));
    }

    #[test]
    fn test_compile_cow_transparent() {
        let compiler = TypeCompiler::new(test_allocator());
        let inner = ResolvedType::Primitive(PrimitiveType::String);
        let result = compiler.compile(&make_generic("Cow", vec![inner]));
        // Cow<T> is transparent
        assert!(matches!(&result, TSType::TSStringKeyword(_)));
    }

    #[test]
    fn test_compile_phantom_data() {
        let compiler = TypeCompiler::new(test_allocator());
        let inner = ResolvedType::Primitive(PrimitiveType::Number);
        let result = compiler.compile(&make_generic("PhantomData", vec![inner]));
        // PhantomData<T> extracts the inner type
        assert!(matches!(&result, TSType::TSNumberKeyword(_)));
    }

    // ------------------------------------------------------------------------
    // Reference Type Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_compile_reference_transparent() {
        let compiler = TypeCompiler::new(test_allocator());
        let result = compiler.compile(&ResolvedType::Reference(ReferenceType {
            element_type: Box::new(ResolvedType::Primitive(PrimitiveType::Number)),
            is_mutable: false,
            lifetime: None,
        }));
        // References are transparent
        assert!(matches!(&result, TSType::TSNumberKeyword(_)));
    }

    #[test]
    fn test_compile_mutable_reference_transparent() {
        let compiler = TypeCompiler::new(test_allocator());
        let result = compiler.compile(&ResolvedType::Reference(ReferenceType {
            element_type: Box::new(ResolvedType::Primitive(PrimitiveType::String)),
            is_mutable: true,
            lifetime: Some("a".to_string()),
        }));
        // Mutable references are also transparent
        assert!(matches!(&result, TSType::TSStringKeyword(_)));
    }

    // ------------------------------------------------------------------------
    // Array and Slice Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_compile_array() {
        let tracker = ShimTracker::new();
        let compiler = TypeCompiler::with_shim_tracker(test_allocator(), &tracker);
        let result = compiler.compile(&ResolvedType::Array {
            element_type: Box::new(ResolvedType::Primitive(PrimitiveType::Number)),
            length: 10,
        });
        // Arrays use Vec<T>
        assert!(is_type_ref(&result, "Vec"));
        assert!(tracker.get_used_types().contains(&"Vec"));
    }

    #[test]
    fn test_compile_slice() {
        let tracker = ShimTracker::new();
        let compiler = TypeCompiler::with_shim_tracker(test_allocator(), &tracker);
        let result = compiler.compile(&ResolvedType::Slice(Box::new(ResolvedType::Primitive(
            PrimitiveType::Number,
        ))));
        // Slices use Slice<T>
        assert!(is_type_ref(&result, "Slice"));
        assert!(tracker.get_used_types().contains(&"Slice"));
    }

    // ------------------------------------------------------------------------
    // Function Type Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_compile_function_type() {
        let compiler = TypeCompiler::new(test_allocator());
        let func = FunctionType {
            param_names: vec!["x".to_string()],
            param_types: vec![ResolvedType::Primitive(PrimitiveType::Number)],
            return_type: Box::new(ResolvedType::Primitive(PrimitiveType::String)),
        };
        let result = compiler.compile(&ResolvedType::Function(func));
        assert!(matches!(result, TSType::TSFunctionType(_)));
    }

    // ------------------------------------------------------------------------
    // Trait Bound Compilation Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_compile_trait_bounds_arithmetic() {
        let compiler = TypeCompiler::new(test_allocator());
        let bounds = vec![make_named("Add"), make_named("Sub")];
        let result = compiler.compile_trait_bounds(&bounds);
        assert!(result.is_some());
        // Should be number | bigint | string
        if let Some(boxed) = result {
            assert!(is_union_type(&boxed, 3));
        }
    }

    #[test]
    fn test_compile_trait_bounds_standard_library() {
        let compiler = TypeCompiler::new(test_allocator());
        let bounds = vec![make_named("Clone"), make_named("Debug")];
        let result = compiler.compile_trait_bounds(&bounds);
        // Standard library traits don't have TS equivalents
        assert!(result.is_none());
    }

    #[test]
    fn test_compile_trait_bounds_user_defined() {
        let compiler = TypeCompiler::new(test_allocator());
        let bounds = vec![make_named("MyTrait")];
        let result = compiler.compile_trait_bounds(&bounds);
        assert!(result.is_some());
        if let Some(boxed) = result {
            assert!(is_type_ref(&boxed, "MyTrait"));
        }
    }

    #[test]
    fn test_compile_trait_bounds_empty() {
        let compiler = TypeCompiler::new(test_allocator());
        let bounds: Vec<ResolvedType> = vec![];
        let result = compiler.compile_trait_bounds(&bounds);
        assert!(result.is_none());
    }

    // ------------------------------------------------------------------------
    // Qualified Associated Type Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_compile_qualified_associated_type() {
        let compiler = TypeCompiler::new(test_allocator());
        let result = compiler.compile(&ResolvedType::QualifiedAssociatedType {
            generic_name: "C".to_string(),
            assoc_type_name: "Item".to_string(),
        });
        // Should be C["Item"]
        assert!(matches!(result, TSType::TSIndexedAccessType(_)));
    }
}
