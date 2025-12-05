use crate::codegen::typescript::shim_tracker::{ShimTracker, ShimType};
use crate::registry::{GenericParam, GenericParamDef, ResolvedType};
use crate::semantic;
use std::collections::HashSet;
use swc_core::common::{DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{TsTupleElement, TsTupleType};
use swc_core::ecma::ast::{
    TsKeywordType, TsKeywordTypeKind, TsType, TsTypeRef, TsUnionOrIntersectionType, TsUnionType,
};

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

    /// Returns the primitive union type: number | bigint | string
    fn primitive_union(&self) -> TsType {
        TsType::TsUnionOrIntersectionType(TsUnionOrIntersectionType::TsUnionType(TsUnionType {
            span: DUMMY_SP,
            types: vec![
                Box::new(TsType::TsKeywordType(TsKeywordType {
                    span: DUMMY_SP,
                    kind: TsKeywordTypeKind::TsNumberKeyword,
                })),
                Box::new(TsType::TsKeywordType(TsKeywordType {
                    span: DUMMY_SP,
                    kind: TsKeywordTypeKind::TsBigIntKeyword,
                })),
                Box::new(TsType::TsKeywordType(TsKeywordType {
                    span: DUMMY_SP,
                    kind: TsKeywordTypeKind::TsStringKeyword,
                })),
            ],
        }))
    }

    pub fn compile(&self, resolved_type: &ResolvedType) -> TsType {
        match resolved_type {
            ResolvedType::Primitive(primitive) => self.compile_primitive(primitive),
            ResolvedType::Named(named_type) => self.compile_named_type(named_type),
            ResolvedType::Generic(generic_type) => self.compile_generic_type(generic_type),
            ResolvedType::Tuple(elements) => self.compile_tuple(elements),
            ResolvedType::Unit => self.compile_unit(),
            ResolvedType::Reference(r) => self.compile(&r.element_type),
            ResolvedType::Array { element_type, .. } => {
                // Fixed-size arrays use Vec<T> for consistency
                self.mark_shim_used(ShimType::Vec);
                let inner_type = self.compile(element_type);
                self.make_ts_type_ref("Vec", vec![Box::new(inner_type)])
            }
            ResolvedType::Slice(element_type) => {
                // Slices use Slice<T> - immutable borrowed view
                self.mark_shim_used(ShimType::Slice);
                let inner_type = self.compile(element_type);
                self.make_ts_type_ref("Slice", vec![Box::new(inner_type)])
            }
            ResolvedType::Never => TsType::TsKeywordType(TsKeywordType {
                span: DUMMY_SP,
                kind: TsKeywordTypeKind::TsNeverKeyword,
            }),
            ResolvedType::Function(func) => self.compile_function_type(func),
            ResolvedType::Unknown => {
                panic!("Codegen encountered ResolvedType::Unknown - this indicates a type resolution failure in semantic analysis")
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
    ) -> TsType {
        TsType::TsIndexedAccessType(swc_core::ecma::ast::TsIndexedAccessType {
            span: DUMMY_SP,
            readonly: false,
            obj_type: Box::new(TsType::TsTypeRef(TsTypeRef {
                span: DUMMY_SP,
                type_name: swc_core::ecma::ast::TsEntityName::Ident(swc_core::ecma::ast::Ident::new(
                    generic_name.into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                )),
                type_params: None,
            })),
            index_type: Box::new(TsType::TsLitType(swc_core::ecma::ast::TsLitType {
                span: DUMMY_SP,
                lit: swc_core::ecma::ast::TsLit::Str(swc_core::ecma::ast::Str {
                    span: DUMMY_SP,
                    value: assoc_type_name.into(),
                    raw: None,
                }),
            })),
        })
    }

    fn compile_function_type(&self, func: &crate::registry::FunctionType) -> TsType {
        use swc_core::ecma::ast::{TsFnOrConstructorType, TsFnParam, TsFnType};

        let params: Vec<TsFnParam> = func
            .param_names
            .iter()
            .zip(func.param_types.iter())
            .map(|(name, ty)| {
                TsFnParam::Ident(swc_core::ecma::ast::BindingIdent {
                    id: swc_core::ecma::ast::Ident::new(
                        name.clone().into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    ),
                    type_ann: Some(Box::new(swc_core::ecma::ast::TsTypeAnn {
                        span: DUMMY_SP,
                        type_ann: Box::new(self.compile(ty)),
                    })),
                })
            })
            .collect();

        let return_type = Box::new(swc_core::ecma::ast::TsTypeAnn {
            span: DUMMY_SP,
            type_ann: Box::new(self.compile(&func.return_type)),
        });

        TsType::TsFnOrConstructorType(TsFnOrConstructorType::TsFnType(TsFnType {
            span: DUMMY_SP,
            params,
            type_params: None,
            type_ann: return_type,
        }))
    }

    fn compile_any(&self) -> TsType {
        TsType::TsKeywordType(TsKeywordType {
            span: DUMMY_SP,
            kind: TsKeywordTypeKind::TsUnknownKeyword,
        })
    }

    fn compile_primitive(&self, primitive: &crate::registry::PrimitiveType) -> TsType {
        let kind = match primitive {
            crate::registry::PrimitiveType::String => TsKeywordTypeKind::TsStringKeyword,
            crate::registry::PrimitiveType::Bool => TsKeywordTypeKind::TsBooleanKeyword,
            crate::registry::PrimitiveType::Number => TsKeywordTypeKind::TsNumberKeyword,
            crate::registry::PrimitiveType::Char => TsKeywordTypeKind::TsStringKeyword,
            crate::registry::PrimitiveType::BigInt => TsKeywordTypeKind::TsBigIntKeyword,
        };
        TsType::TsKeywordType(TsKeywordType {
            span: DUMMY_SP,
            kind,
        })
    }

    fn compile_named_type(&self, named_type: &crate::registry::NamedType) -> TsType {
        // If this is an arithmetic generic, substitute with the primitive union
        if self.arithmetic_generics.contains(&named_type.name) {
            return self.primitive_union();
        }

        // If this is an associated type, compile as `this["TypeName"]`
        if self.associated_types.contains(&named_type.name) {
            return TsType::TsIndexedAccessType(swc_core::ecma::ast::TsIndexedAccessType {
                span: DUMMY_SP,
                readonly: false,
                obj_type: Box::new(TsType::TsThisType(swc_core::ecma::ast::TsThisType {
                    span: DUMMY_SP,
                })),
                index_type: Box::new(TsType::TsLitType(swc_core::ecma::ast::TsLitType {
                    span: DUMMY_SP,
                    lit: swc_core::ecma::ast::TsLit::Str(swc_core::ecma::ast::Str {
                        span: DUMMY_SP,
                        value: named_type.name.clone().into(),
                        raw: None,
                    }),
                })),
            });
        }

        let type_name = swc_core::ecma::ast::Ident::new(
            named_type.name.clone().into(),
            DUMMY_SP,
            SyntaxContext::empty(),
        );
        TsType::TsTypeRef(TsTypeRef {
            span: DUMMY_SP,
            type_name: swc_core::ecma::ast::TsEntityName::Ident(type_name),
            type_params: None,
        })
    }

    fn extract_type<'p>(&self, param: &'p GenericParam) -> Option<&'p ResolvedType> {
        match param {
            GenericParam::Type(t) => Some(t),
            _ => None,
        }
    }

    fn compile_generic_type(&self, generic_type: &crate::registry::GenericType) -> TsType {
        match generic_type.base.name.as_str() {
            // Option<T> -> T | null
            "Option" => {
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|p| self.extract_type(p))
                {
                    let inner_type = self.compile(inner);
                    let null_type = TsType::TsKeywordType(TsKeywordType {
                        span: DUMMY_SP,
                        kind: TsKeywordTypeKind::TsNullKeyword,
                    });
                    return TsType::TsUnionOrIntersectionType(
                        TsUnionOrIntersectionType::TsUnionType(TsUnionType {
                            span: DUMMY_SP,
                            types: vec![Box::new(inner_type), Box::new(null_type)],
                        }),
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
                    .and_then(|p| self.extract_type(p))
                {
                    let inner_type = self.compile(inner);
                    return self.make_ts_type_ref("Vec", vec![Box::new(inner_type)]);
                }
                self.make_ts_type_ref("Vec", vec![Box::new(self.compile_any())])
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
                    return self.make_ts_type_ref("VecDeque", vec![Box::new(inner_type)]);
                }
                self.make_ts_type_ref("VecDeque", vec![Box::new(self.compile_any())])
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
                    return self.make_ts_type_ref("LinkedList", vec![Box::new(inner_type)]);
                }
                self.make_ts_type_ref("LinkedList", vec![Box::new(self.compile_any())])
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
                    return self.make_ts_type_ref("BinaryHeap", vec![Box::new(inner_type)]);
                }
                self.make_ts_type_ref("BinaryHeap", vec![Box::new(self.compile_any())])
            }
            // Result<T, E> -> { ok: T } | { err: E } (discriminated union)
            "Result" => {
                let mut params_iter = generic_type.params.iter();
                let ok_type = params_iter.next().and_then(|p| self.extract_type(p));
                let err_type = params_iter.next().and_then(|p| self.extract_type(p));

                match (ok_type, err_type) {
                    (Some(ok), Some(err)) => {
                        // Create discriminated union: { ok: true, value: T } | { ok: false, error: E }
                        let ok_variant = self.make_result_variant(true, self.compile(ok));
                        let err_variant = self.make_result_variant(false, self.compile(err));
                        TsType::TsUnionOrIntersectionType(TsUnionOrIntersectionType::TsUnionType(
                            TsUnionType {
                                span: DUMMY_SP,
                                types: vec![Box::new(ok_variant), Box::new(err_variant)],
                            },
                        ))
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
                    .and_then(|p| self.extract_type(p))
                {
                    return self.compile(inner);
                }
                self.compile_any()
            }
            // HashMap<K, V> -> HashMap<K, V> (shim class)
            "HashMap" => {
                self.mark_shim_used(ShimType::HashMap);
                let mut params_iter = generic_type.params.iter();
                let key_type = params_iter.next().and_then(|p| self.extract_type(p));
                let value_type = params_iter.next().and_then(|p| self.extract_type(p));

                match (key_type, value_type) {
                    (Some(k), Some(v)) => self.make_ts_type_ref(
                        "HashMap",
                        vec![Box::new(self.compile(k)), Box::new(self.compile(v))],
                    ),
                    _ => self.compile_any(),
                }
            }
            // BTreeMap<K, V> -> BTreeMap<K, V> (shim class)
            "BTreeMap" => {
                self.mark_shim_used(ShimType::BTreeMap);
                let mut params_iter = generic_type.params.iter();
                let key_type = params_iter.next().and_then(|p| self.extract_type(p));
                let value_type = params_iter.next().and_then(|p| self.extract_type(p));

                match (key_type, value_type) {
                    (Some(k), Some(v)) => self.make_ts_type_ref(
                        "BTreeMap",
                        vec![Box::new(self.compile(k)), Box::new(self.compile(v))],
                    ),
                    _ => self.compile_any(),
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
                    return self.make_ts_type_ref("HashSet", vec![Box::new(self.compile(inner))]);
                }
                self.compile_any()
            }
            // BTreeSet<T> -> BTreeSet<T> (shim class)
            "BTreeSet" => {
                self.mark_shim_used(ShimType::BTreeSet);
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|p| self.extract_type(p))
                {
                    return self.make_ts_type_ref("BTreeSet", vec![Box::new(self.compile(inner))]);
                }
                self.compile_any()
            }
            // Cow<T> -> T (transparent for TsCodegen purposes)
            "Cow" => {
                if let Some(inner) = generic_type
                    .params
                    .first()
                    .and_then(|p| self.extract_type(p))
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
                    .and_then(|p| self.extract_type(p))
                {
                    return self.compile(inner);
                }
                // Fallback if no type parameter
                TsType::TsKeywordType(TsKeywordType {
                    span: DUMMY_SP,
                    kind: TsKeywordTypeKind::TsNeverKeyword,
                })
            }
            // Formatter (from fmt::Formatter) -> any (used in Display trait, just pass through)
            "Formatter" => self.compile_any(),
            // Instant -> number (timestamp)
            "Instant" => TsType::TsKeywordType(TsKeywordType {
                span: DUMMY_SP,
                kind: TsKeywordTypeKind::TsNumberKeyword,
            }),
            // SystemTime -> Date
            "SystemTime" => {
                let type_name =
                    swc_core::ecma::ast::Ident::new("Date".into(), DUMMY_SP, SyntaxContext::empty());
                TsType::TsTypeRef(TsTypeRef {
                    span: DUMMY_SP,
                    type_name: swc_core::ecma::ast::TsEntityName::Ident(type_name),
                    type_params: None,
                })
            }
            // Duration -> number (milliseconds)
            "Duration" => TsType::TsKeywordType(TsKeywordType {
                span: DUMMY_SP,
                kind: TsKeywordTypeKind::TsNumberKeyword,
            }),
            // Default: keep as generic type reference
            _ => {
                let base_type_name = swc_core::ecma::ast::Ident::new(
                    generic_type.base.name.clone().into(),
                    DUMMY_SP,
                    SyntaxContext::empty(),
                );

                let params: Vec<Box<TsType>> = generic_type
                    .params
                    .iter()
                    .filter_map(|p| self.extract_type(p).map(|t| Box::new(self.compile(t))))
                    .collect();

                let type_params = if params.is_empty() {
                    None
                } else {
                    Some(Box::new(swc_core::ecma::ast::TsTypeParamInstantiation {
                        span: DUMMY_SP,
                        params,
                    }))
                };

                TsType::TsTypeRef(TsTypeRef {
                    span: DUMMY_SP,
                    type_name: swc_core::ecma::ast::TsEntityName::Ident(base_type_name),
                    type_params,
                })
            }
        }
    }

    /// Helper to create a Result variant type: { ok: true/false, value/error: T }
    fn make_result_variant(&self, is_ok: bool, inner_type: TsType) -> TsType {
        use swc_core::ecma::ast::{TsLit, TsLitType, TsPropertySignature, TsTypeLit};

        let (tag_value, field_name) = if is_ok {
            (true, "value")
        } else {
            (false, "error")
        };

        let ok_prop = TsPropertySignature {
            span: DUMMY_SP,
            readonly: true,
            key: Box::new(swc_core::ecma::ast::Expr::Ident(swc_core::ecma::ast::Ident::new(
                "ok".into(),
                DUMMY_SP,
                SyntaxContext::empty(),
            ))),
            computed: false,
            optional: false,
            type_ann: Some(Box::new(swc_core::ecma::ast::TsTypeAnn {
                span: DUMMY_SP,
                type_ann: Box::new(TsType::TsLitType(TsLitType {
                    span: DUMMY_SP,
                    lit: TsLit::Bool(swc_core::ecma::ast::Bool {
                        span: DUMMY_SP,
                        value: tag_value,
                    }),
                })),
            })),
        };

        let value_prop = TsPropertySignature {
            span: DUMMY_SP,
            readonly: false,
            key: Box::new(swc_core::ecma::ast::Expr::Ident(swc_core::ecma::ast::Ident::new(
                field_name.into(),
                DUMMY_SP,
                SyntaxContext::empty(),
            ))),
            computed: false,
            optional: false,
            type_ann: Some(Box::new(swc_core::ecma::ast::TsTypeAnn {
                span: DUMMY_SP,
                type_ann: Box::new(inner_type),
            })),
        };

        TsType::TsTypeLit(TsTypeLit {
            span: DUMMY_SP,
            members: vec![
                swc_core::ecma::ast::TsTypeElement::TsPropertySignature(ok_prop),
                swc_core::ecma::ast::TsTypeElement::TsPropertySignature(value_prop),
            ],
        })
    }

    /// Helper to create a TypeScript type reference with parameters
    #[allow(clippy::vec_box)] // Required by SWC's TsTypeParamInstantiation type
    fn make_ts_type_ref(&self, name: &str, params: Vec<Box<TsType>>) -> TsType {
        let type_name = swc_core::ecma::ast::Ident::new(name.into(), DUMMY_SP, SyntaxContext::empty());

        let type_params = if params.is_empty() {
            None
        } else {
            Some(Box::new(swc_core::ecma::ast::TsTypeParamInstantiation {
                span: DUMMY_SP,
                params,
            }))
        };

        TsType::TsTypeRef(TsTypeRef {
            span: DUMMY_SP,
            type_name: swc_core::ecma::ast::TsEntityName::Ident(type_name),
            type_params,
        })
    }

    fn compile_tuple(&self, elements: &[ResolvedType]) -> TsType {
        let elem_types = elements
            .iter()
            .map(|el| TsTupleElement {
                span: DUMMY_SP,
                label: None,
                ty: Box::new(self.compile(el)),
            })
            .collect();

        TsType::TsTupleType(TsTupleType {
            span: DUMMY_SP,
            elem_types,
        })
    }

    fn compile_unit(&self) -> TsType {
        TsType::TsKeywordType(TsKeywordType {
            span: DUMMY_SP,
            kind: TsKeywordTypeKind::TsUndefinedKeyword,
        })
    }

    /// Compile a list of trait bounds to a TypeScript constraint type.
    /// Returns None if no meaningful constraint can be derived.
    pub fn compile_trait_bounds(&self, bounds: &[ResolvedType]) -> Option<Box<TsType>> {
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
            let number_type = TsType::TsKeywordType(TsKeywordType {
                span: DUMMY_SP,
                kind: TsKeywordTypeKind::TsNumberKeyword,
            });
            let bigint_type = TsType::TsKeywordType(TsKeywordType {
                span: DUMMY_SP,
                kind: TsKeywordTypeKind::TsBigIntKeyword,
            });
            let string_type = TsType::TsKeywordType(TsKeywordType {
                span: DUMMY_SP,
                kind: TsKeywordTypeKind::TsStringKeyword,
            });

            return Some(Box::new(TsType::TsUnionOrIntersectionType(
                TsUnionOrIntersectionType::TsUnionType(TsUnionType {
                    span: DUMMY_SP,
                    types: vec![
                        Box::new(number_type),
                        Box::new(bigint_type),
                        Box::new(string_type),
                    ],
                }),
            )));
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
                return Some(Box::new(TsType::TsTypeRef(TsTypeRef {
                    span: DUMMY_SP,
                    type_name: swc_core::ecma::ast::TsEntityName::Ident(swc_core::ecma::ast::Ident::new(
                        user_traits[0].into(),
                        DUMMY_SP,
                        SyntaxContext::empty(),
                    )),
                    type_params: None,
                })));
            } else {
                // Multiple traits: use intersection type
                let types: Vec<Box<TsType>> = user_traits
                    .iter()
                    .map(|name| {
                        Box::new(TsType::TsTypeRef(TsTypeRef {
                            span: DUMMY_SP,
                            type_name: swc_core::ecma::ast::TsEntityName::Ident(swc_core::ecma::ast::Ident::new(
                                (*name).into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            )),
                            type_params: None,
                        }))
                    })
                    .collect();
                return Some(Box::new(TsType::TsUnionOrIntersectionType(
                    TsUnionOrIntersectionType::TsIntersectionType(
                        swc_core::ecma::ast::TsIntersectionType {
                            span: DUMMY_SP,
                            types,
                        },
                    ),
                )));
            }
        }

        // Other traits like Clone, Copy, Debug, Display, etc. don't have TS equivalents
        // so we don't emit a constraint
        None
    }
}
