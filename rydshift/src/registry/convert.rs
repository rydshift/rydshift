//! Conversion from raw rustdoc JSON types to semantic types.
//!
//! This module handles converting rustdoc JSON directly to SymbolInfo for
//! storage in the SurrealDB-backed symbol database.

use super::RegistryError;
use super::parser::*;
use super::{
    EnumVariant as SemanticEnumVariant, FunctionType as SemanticFunctionType,
    GenericParam as SemanticGenericParam, GenericParamDef as SemanticGenericParamDef,
    GenericType as SemanticGenericType, ImplInfo as SemanticImplInfo, ModuleId,
    NamedType as SemanticNamedType, PrimitiveType as SemanticPrimitiveType,
    ReferenceType as SemanticReferenceType, ResolvedType, StructKind as SemanticStructKind,
    SymbolId, SymbolInfo,
};
use std::collections::HashMap;

/// A symbol entry: (full_path, simple_name, SymbolInfo)
pub type SymbolEntry = (String, String, SymbolInfo);

/// A trait impl entry: (type_path, trait_path, ImplInfo)
pub type ImplEntry = (String, String, SemanticImplInfo);

/// Convert rustdoc JSON directly to SymbolInfo and ImplInfo collections.
///
/// This function produces data ready for storage in the SurrealDB-backed symbol database.
///
/// Returns:
/// - Vec of (full_path, simple_name, SymbolInfo) for all symbols
/// - Vec of (type_path, trait_path, SemanticImplInfo) for all trait implementations
pub fn from_rustdoc_to_symbols(
    json: &RustdocJson,
) -> Result<(Vec<SymbolEntry>, Vec<ImplEntry>), RegistryError> {
    let module_id = ModuleId::default(); // Standard library module ID
    let mut symbols = Vec::new();
    let mut impls = Vec::new();

    // First pass: convert all items to SymbolInfo
    for (id, raw_item) in &json.index {
        // Get path from paths map
        let path = json
            .paths
            .get(id)
            .map(|p| p.path.clone())
            .unwrap_or_default();

        if let Some(symbol) = rustdoc_to_symbol_info(raw_item, &path, json, module_id) {
            let full_path = path.join("::");
            let simple_name = raw_item.name.clone().unwrap_or_default();

            if !full_path.is_empty() && !simple_name.is_empty() {
                symbols.push((full_path, simple_name, symbol));
            }
        }

        // Extract trait implementations and methods from impl blocks
        if let RawItemKind::Impl(impl_raw) = &raw_item.inner {
            // Get the type path for method storage
            if let Some(type_path) = convert_type_to_path(&impl_raw.for_) {
                // Extract methods from this impl block (both inherent and trait impls)
                let method_symbols =
                    extract_methods_from_impl(impl_raw, &type_path, json, module_id);
                symbols.extend(method_symbols);
            }

            // Also extract trait impl info for trait impls
            if let Some((type_path, trait_path, impl_info)) =
                extract_semantic_impl_info(impl_raw, json, module_id)
            {
                impls.push((type_path, trait_path, impl_info));
            }
        }
    }

    Ok((symbols, impls))
}

/// Extract method symbols from an impl block.
///
/// Creates SymbolInfo::Function entries with full paths like `std::vec::Vec::push`.
fn extract_methods_from_impl(
    impl_raw: &RawImpl,
    type_path: &str,
    json: &RustdocJson,
    module_id: ModuleId,
) -> Vec<SymbolEntry> {
    let mut methods = Vec::new();

    for item_id in &impl_raw.items {
        if let Some(item) = json.index.get(item_id)
            && let RawItemKind::Function(f) | RawItemKind::Method(f) = &item.inner
            && let Some(method_name) = &item.name
        {
            // Create full path like std::vec::Vec::push
            let full_path = format!("{}::{}", type_path, method_name);

            let symbol = SymbolInfo::Function {
                name: method_name.clone(),
                signature: convert_raw_function_to_semantic_type(f, module_id),
                generics: convert_raw_generics_to_semantic_param_defs(&f.generics, module_id),
                owner_type: Some(type_path.to_string()),
                param_patterns: vec![],
            };

            methods.push((full_path, method_name.clone(), symbol));
        }
    }

    methods
}

/// Extract the path from a RawType (for impl type paths).
fn convert_type_to_path(ty: &RawType) -> Option<String> {
    match ty {
        RawType::ResolvedPath { path, .. } => Some(path.clone()),
        RawType::Primitive(name) => Some(name.clone()),
        _ => None,
    }
}

// ============================================================================
// Phase 4: Direct RawType → ResolvedType conversion (for SymbolInfo)
// ============================================================================

/// Convert a RawType directly to ResolvedType for use in SymbolInfo.
///
/// This function converts rustdoc JSON types directly to our semantic IR types,
/// bypassing the intermediate TypeRef representation. This is used when populating
/// the SurrealDB-backed symbol storage.
pub fn convert_raw_type_to_resolved(raw: &RawType, module_id: ModuleId) -> ResolvedType {
    match raw {
        RawType::Primitive(name) => convert_raw_primitive_to_resolved(name),

        RawType::ResolvedPath { path, args, .. } => {
            let named = SemanticNamedType {
                name: path.clone(),
                id: SymbolId::stdlib_placeholder(),
                module: module_id,
            };

            match args {
                Some(args) => {
                    let params = convert_raw_generic_args_to_semantic_params(args, module_id);
                    if params.is_empty() {
                        ResolvedType::Named(named)
                    } else {
                        ResolvedType::Generic(SemanticGenericType {
                            base: Box::new(named),
                            params,
                        })
                    }
                }
                None => ResolvedType::Named(named),
            }
        }

        RawType::Generic(name) => {
            // Generic type parameter (e.g., T, U) - represent as a named type
            // with a placeholder ID. The actual binding will be resolved at call site.
            ResolvedType::Named(SemanticNamedType {
                name: name.clone(),
                id: SymbolId::stdlib_placeholder(),
                module: module_id,
            })
        }

        RawType::Tuple(types) => {
            if types.is_empty() {
                ResolvedType::Unit
            } else {
                ResolvedType::Tuple(
                    types
                        .iter()
                        .map(|t| convert_raw_type_to_resolved(t, module_id))
                        .collect(),
                )
            }
        }

        RawType::BorrowedRef {
            lifetime,
            is_mutable,
            type_,
        } => ResolvedType::Reference(SemanticReferenceType {
            element_type: Box::new(convert_raw_type_to_resolved(type_, module_id)),
            is_mutable: *is_mutable,
            lifetime: lifetime.clone(),
        }),

        RawType::Slice(inner) => {
            ResolvedType::Slice(Box::new(convert_raw_type_to_resolved(inner, module_id)))
        }

        RawType::Array { type_, len } => ResolvedType::Array {
            element_type: Box::new(convert_raw_type_to_resolved(type_, module_id)),
            length: len.parse().unwrap_or(0),
        },

        RawType::FunctionPointer(fp) => {
            let param_names: Vec<String> =
                fp.sig.inputs.iter().map(|(name, _)| name.clone()).collect();
            let param_types: Vec<ResolvedType> = fp
                .sig
                .inputs
                .iter()
                .map(|(_, ty)| convert_raw_type_to_resolved(ty, module_id))
                .collect();
            let return_type = fp
                .sig
                .output
                .as_ref()
                .map(|t| convert_raw_type_to_resolved(t, module_id))
                .unwrap_or(ResolvedType::Unit);

            ResolvedType::Function(SemanticFunctionType {
                param_names,
                param_types,
                return_type: Box::new(return_type),
            })
        }

        RawType::RawPointer { type_, .. } => {
            // Raw pointers are treated as references in our IR (we don't distinguish)
            ResolvedType::Reference(SemanticReferenceType {
                element_type: Box::new(convert_raw_type_to_resolved(type_, module_id)),
                is_mutable: true, // Assume mutable for raw pointers
                lifetime: None,
            })
        }

        RawType::DynTrait { traits, .. } => {
            // For dyn traits, use the first trait as the main type
            if let Some(first) = traits.first() {
                let named = SemanticNamedType {
                    name: format!("dyn {}", first.trait_.path),
                    id: SymbolId::stdlib_placeholder(),
                    module: module_id,
                };
                ResolvedType::Named(named)
            } else {
                ResolvedType::Unknown
            }
        }

        RawType::ImplTrait(bounds) => {
            // For impl traits, use the first bound as the main type
            if let Some(RawGenericBound::TraitBound { trait_, .. }) = bounds.first() {
                let named = SemanticNamedType {
                    name: format!("impl {}", trait_.path),
                    id: SymbolId::stdlib_placeholder(),
                    module: module_id,
                };
                ResolvedType::Named(named)
            } else {
                ResolvedType::Unknown
            }
        }

        RawType::QualifiedPath {
            name, self_type, ..
        } => {
            // Qualified path like <T as Iterator>::Item
            // For now, represent as a qualified associated type if self_type is a generic
            if let RawType::Generic(generic_name) = self_type.as_ref() {
                ResolvedType::QualifiedAssociatedType {
                    generic_name: generic_name.clone(),
                    assoc_type_name: name.clone(),
                }
            } else {
                // For concrete types, try to resolve later
                ResolvedType::Unknown
            }
        }

        RawType::Infer => ResolvedType::Unknown,

        RawType::Pat { type_, .. } => convert_raw_type_to_resolved(type_, module_id),
    }
}

/// Convert a primitive type name to ResolvedType::Primitive.
fn convert_raw_primitive_to_resolved(name: &str) -> ResolvedType {
    let prim = match name {
        "bool" => SemanticPrimitiveType::Bool,
        "char" => SemanticPrimitiveType::Char,
        "str" => SemanticPrimitiveType::String,
        // Integer types map to Number (JS) or BigInt (for large integers)
        "u8" | "u16" | "u32" | "i8" | "i16" | "i32" | "usize" | "isize" | "f32" | "f64" => {
            SemanticPrimitiveType::Number
        }
        "u64" | "u128" | "i64" | "i128" => SemanticPrimitiveType::BigInt,
        _ => return ResolvedType::Unknown,
    };
    ResolvedType::Primitive(prim)
}

/// Convert RawGenericArgs to Vec<SemanticGenericParam>.
fn convert_raw_generic_args_to_semantic_params(
    args: &RawGenericArgs,
    module_id: ModuleId,
) -> Vec<SemanticGenericParam> {
    match args {
        RawGenericArgs::AngleBracketed { args } => args
            .iter()
            .filter_map(|arg| match arg {
                RawGenericArg::Type(ty) => Some(SemanticGenericParam::Type(
                    convert_raw_type_to_resolved(ty, module_id),
                )),
                RawGenericArg::Lifetime(lt) => Some(SemanticGenericParam::Lifetime(lt.clone())),
                RawGenericArg::Const(c) => c
                    .value
                    .as_ref()
                    .and_then(|v| v.parse::<u64>().ok().map(SemanticGenericParam::Const)),
                RawGenericArg::Infer => None,
            })
            .collect(),
        RawGenericArgs::Parenthesized { inputs, output } => {
            // For Fn traits - collect input types, output is separate
            let mut params: Vec<SemanticGenericParam> = inputs
                .iter()
                .map(|t| SemanticGenericParam::Type(convert_raw_type_to_resolved(t, module_id)))
                .collect();
            if let Some(out) = output {
                params.push(SemanticGenericParam::Type(convert_raw_type_to_resolved(
                    out, module_id,
                )));
            }
            params
        }
    }
}

/// Convert RawGenerics to Vec<SemanticGenericParamDef> for SymbolInfo.
pub fn convert_raw_generics_to_semantic_param_defs(
    generics: &RawGenerics,
    module_id: ModuleId,
) -> Vec<SemanticGenericParamDef> {
    generics
        .params
        .iter()
        .filter_map(|p| match &p.kind {
            RawGenericParamKind::Type { bounds, .. } => {
                let resolved_bounds: Vec<ResolvedType> = bounds
                    .iter()
                    .filter_map(|b| match b {
                        RawGenericBound::TraitBound { trait_, .. } => {
                            Some(ResolvedType::Named(SemanticNamedType {
                                name: trait_.path.clone(),
                                id: SymbolId::stdlib_placeholder(),
                                module: module_id,
                            }))
                        }
                        _ => None,
                    })
                    .collect();
                Some(SemanticGenericParamDef {
                    name: p.name.clone(),
                    bounds: resolved_bounds,
                })
            }
            // Skip lifetime and const generics for now
            _ => None,
        })
        .collect()
}

// ============================================================================
// Phase 4.2: RawItem → SymbolInfo conversion
// ============================================================================

/// Convert a raw rustdoc item directly to SymbolInfo.
///
/// This function converts rustdoc JSON items directly to our semantic SymbolInfo,
/// bypassing the intermediate RegistryItem representation. This is used when
/// populating the SurrealDB-backed symbol storage.
pub fn rustdoc_to_symbol_info(
    raw: &RawItem,
    path: &[String],
    json: &RustdocJson,
    module_id: ModuleId,
) -> Option<SymbolInfo> {
    match &raw.inner {
        RawItemKind::Struct(s) => Some(convert_struct_to_symbol_info(raw, s, json, module_id)),
        RawItemKind::Enum(e) => Some(convert_enum_to_symbol_info(raw, e, json, module_id)),
        RawItemKind::Trait(t) => Some(convert_trait_to_symbol_info(raw, t, path, json, module_id)),
        RawItemKind::Function(f) | RawItemKind::Method(f) => {
            Some(convert_function_to_symbol_info(raw, f, module_id))
        }
        RawItemKind::Constant(c) => Some(convert_constant_to_symbol_info(raw, c, module_id)),
        RawItemKind::TypeAlias(ta) => Some(convert_type_alias_to_symbol_info(raw, ta, module_id)),
        RawItemKind::Module(_) => {
            // Modules are represented as part of the path hierarchy, not as symbols
            None
        }
        _ => None,
    }
}

/// Convert a RawStruct to SymbolInfo::Struct.
fn convert_struct_to_symbol_info(
    raw: &RawItem,
    s: &RawStruct,
    json: &RustdocJson,
    module_id: ModuleId,
) -> SymbolInfo {
    let (kind, fields) = match &s.kind {
        RawStructKind::Unit => (SemanticStructKind::Unit, vec![]),
        RawStructKind::Tuple { fields } => {
            let field_defs: Vec<(String, ResolvedType)> = fields
                .iter()
                .enumerate()
                .filter_map(|(idx, field_id)| {
                    field_id.as_ref().and_then(|id| {
                        json.index.get(id).map(|item| {
                            let ty = if let RawItemKind::StructField(raw_ty) = &item.inner {
                                convert_raw_type_to_resolved(raw_ty, module_id)
                            } else {
                                ResolvedType::Unknown
                            };
                            (idx.to_string(), ty)
                        })
                    })
                })
                .collect();
            (SemanticStructKind::Tuple, field_defs)
        }
        RawStructKind::Plain { fields } => {
            let field_defs: Vec<(String, ResolvedType)> = fields
                .iter()
                .filter_map(|field_id| {
                    json.index.get(field_id).map(|item| {
                        let ty = if let RawItemKind::StructField(raw_ty) = &item.inner {
                            convert_raw_type_to_resolved(raw_ty, module_id)
                        } else {
                            ResolvedType::Unknown
                        };
                        let name = item.name.clone().unwrap_or_default();
                        (name, ty)
                    })
                })
                .collect();
            (SemanticStructKind::Plain, field_defs)
        }
    };

    SymbolInfo::Struct {
        name: raw.name.clone().unwrap_or_default(),
        kind,
        fields,
        generics: convert_raw_generics_to_semantic_param_defs(&s.generics, module_id),
        inherent_methods: HashMap::new(), // Populated separately from impl blocks
        implemented_traits: HashMap::new(),
    }
}

/// Convert a RawEnum to SymbolInfo::Enum.
fn convert_enum_to_symbol_info(
    raw: &RawItem,
    e: &RawEnum,
    json: &RustdocJson,
    module_id: ModuleId,
) -> SymbolInfo {
    let variants: HashMap<String, SemanticEnumVariant> = e
        .variants
        .iter()
        .filter_map(|variant_id| {
            json.index.get(variant_id).map(|item| {
                let name = item.name.clone().unwrap_or_default();
                let variant = if let RawItemKind::Variant(v) = &item.inner {
                    match v {
                        RawVariant::Plain => SemanticEnumVariant::Unit,
                        RawVariant::Tuple { fields } => {
                            let types: Vec<ResolvedType> = fields
                                .iter()
                                .filter_map(|field_id| {
                                    field_id.as_ref().and_then(|id| {
                                        json.index.get(id).and_then(|f| {
                                            if let RawItemKind::StructField(raw_ty) = &f.inner {
                                                Some(convert_raw_type_to_resolved(
                                                    raw_ty, module_id,
                                                ))
                                            } else {
                                                None
                                            }
                                        })
                                    })
                                })
                                .collect();
                            SemanticEnumVariant::Tuple(types)
                        }
                        RawVariant::Struct { fields } => {
                            let field_defs: Vec<(String, ResolvedType)> = fields
                                .iter()
                                .filter_map(|field_id| {
                                    json.index.get(field_id).map(|f| {
                                        let ty = if let RawItemKind::StructField(raw_ty) = &f.inner
                                        {
                                            convert_raw_type_to_resolved(raw_ty, module_id)
                                        } else {
                                            ResolvedType::Unknown
                                        };
                                        (f.name.clone().unwrap_or_default(), ty)
                                    })
                                })
                                .collect();
                            SemanticEnumVariant::Struct(field_defs)
                        }
                    }
                } else {
                    SemanticEnumVariant::Unit
                };
                (name, variant)
            })
        })
        .collect();

    SymbolInfo::Enum {
        name: raw.name.clone().unwrap_or_default(),
        variants,
        generics: convert_raw_generics_to_semantic_param_defs(&e.generics, module_id),
        inherent_methods: HashMap::new(),
        implemented_traits: HashMap::new(),
    }
}

/// Convert a RawTrait to SymbolInfo::Trait.
fn convert_trait_to_symbol_info(
    raw: &RawItem,
    t: &RawTrait,
    _path: &[String],
    json: &RustdocJson,
    module_id: ModuleId,
) -> SymbolInfo {
    // Extract supertraits
    let supertraits: Vec<ResolvedType> = t
        .bounds
        .iter()
        .filter_map(|bound| {
            if let RawGenericBound::TraitBound { trait_, .. } = bound {
                Some(ResolvedType::Named(SemanticNamedType {
                    name: trait_.path.clone(),
                    id: SymbolId::stdlib_placeholder(),
                    module: module_id,
                }))
            } else {
                None
            }
        })
        .collect();

    // Extract associated types
    let associated_types: Vec<String> = t
        .items
        .iter()
        .filter_map(|item_id| {
            json.index.get(item_id).and_then(|item| {
                if matches!(&item.inner, RawItemKind::AssocType(_)) {
                    item.name.clone()
                } else {
                    None
                }
            })
        })
        .collect();

    // Extract method signatures
    let method_signatures: HashMap<String, SemanticFunctionType> = t
        .items
        .iter()
        .filter_map(|item_id| {
            json.index.get(item_id).and_then(|item| {
                if let RawItemKind::Function(f) | RawItemKind::Method(f) = &item.inner {
                    let name = item.name.clone()?;
                    let sig = convert_raw_function_to_semantic_type(f, module_id);
                    Some((name, sig))
                } else {
                    None
                }
            })
        })
        .collect();

    SymbolInfo::Trait {
        name: raw.name.clone().unwrap_or_default(),
        generics: convert_raw_generics_to_semantic_param_defs(&t.generics, module_id),
        supertraits,
        associated_types,
        method_signatures,
    }
}

/// Convert a RawFunction to SymbolInfo::Function.
fn convert_function_to_symbol_info(
    raw: &RawItem,
    f: &RawFunction,
    module_id: ModuleId,
) -> SymbolInfo {
    SymbolInfo::Function {
        name: raw.name.clone().unwrap_or_default(),
        signature: convert_raw_function_to_semantic_type(f, module_id),
        generics: convert_raw_generics_to_semantic_param_defs(&f.generics, module_id),
        owner_type: None, // Will be set when processing impl blocks
        param_patterns: vec![],
    }
}

/// Convert a RawConstant to SymbolInfo::Constant.
fn convert_constant_to_symbol_info(
    raw: &RawItem,
    c: &RawConstant,
    module_id: ModuleId,
) -> SymbolInfo {
    SymbolInfo::Constant {
        name: raw.name.clone().unwrap_or_default(),
        ty: convert_raw_type_to_resolved(&c.type_, module_id),
        value: c.const_.value.clone(),
    }
}

/// Convert a RawTypeAlias to SymbolInfo::TypeAlias.
fn convert_type_alias_to_symbol_info(
    raw: &RawItem,
    ta: &RawTypeAlias,
    module_id: ModuleId,
) -> SymbolInfo {
    SymbolInfo::TypeAlias {
        name: raw.name.clone().unwrap_or_default(),
        target: convert_raw_type_to_resolved(&ta.type_, module_id),
    }
}

/// Convert a RawFunction signature to SemanticFunctionType.
fn convert_raw_function_to_semantic_type(
    f: &RawFunction,
    module_id: ModuleId,
) -> SemanticFunctionType {
    let param_names: Vec<String> = f
        .sig
        .inputs
        .iter()
        .filter(|(name, _)| name != "self")
        .map(|(name, _)| name.clone())
        .collect();

    let param_types: Vec<ResolvedType> = f
        .sig
        .inputs
        .iter()
        .filter(|(name, _)| name != "self")
        .map(|(_, ty)| convert_raw_type_to_resolved(ty, module_id))
        .collect();

    let return_type = f
        .sig
        .output
        .as_ref()
        .map(|t| convert_raw_type_to_resolved(t, module_id))
        .unwrap_or(ResolvedType::Unit);

    SemanticFunctionType {
        param_names,
        param_types,
        return_type: Box::new(return_type),
    }
}

// ============================================================================
// Phase 4.3: Extract ImplInfo for semantic module
// ============================================================================

/// Extract SemanticImplInfo from a RawImpl for trait implementations.
///
/// Returns (type_path, trait_path, impl_info) if this is a trait impl,
/// or None for inherent impls.
pub fn extract_semantic_impl_info(
    impl_raw: &RawImpl,
    json: &RustdocJson,
    module_id: ModuleId,
) -> Option<(String, String, SemanticImplInfo)> {
    // Only trait impls, not inherent impls
    let trait_ref = impl_raw.trait_.as_ref()?;
    let type_path = convert_type_to_path(&impl_raw.for_)?;
    let trait_path = trait_ref.path.clone();

    // Extract generic bindings from impl
    // For `impl<T> Iterator for Vec<T>`, this maps T -> the actual type param
    let generic_bindings = build_generic_bindings_from_impl(impl_raw, module_id);

    // Extract associated types
    let associated_types: HashMap<String, ResolvedType> = impl_raw
        .items
        .iter()
        .filter_map(|item_id| {
            json.index.get(item_id).and_then(|item| {
                if let RawItemKind::AssocType(at) = &item.inner {
                    let ty = at.type_.as_ref()?;
                    Some((
                        item.name.clone()?,
                        convert_raw_type_to_resolved(ty, module_id),
                    ))
                } else {
                    None
                }
            })
        })
        .collect();

    Some((
        type_path,
        trait_path.clone(),
        SemanticImplInfo {
            trait_name: trait_path,
            generic_bindings,
            associated_types,
        },
    ))
}

/// Build generic bindings from an impl block.
///
/// For `impl<T> Iterator for Vec<T>`, returns {"T" -> ResolvedType::Named("T")}.
/// These bindings are used to substitute generic parameters in method signatures.
fn build_generic_bindings_from_impl(
    impl_raw: &RawImpl,
    module_id: ModuleId,
) -> HashMap<String, ResolvedType> {
    let mut bindings = HashMap::new();

    // Get the type params from the impl's generics
    let type_param_names: Vec<&str> = impl_raw
        .generics
        .params
        .iter()
        .filter_map(|p| {
            if matches!(p.kind, RawGenericParamKind::Type { .. }) {
                Some(p.name.as_str())
            } else {
                None
            }
        })
        .collect();

    // Extract generic args from the self type (for_)
    let self_type_args = match &impl_raw.for_ {
        RawType::ResolvedPath { args, .. } => args.as_ref(),
        _ => None,
    };

    if let Some(args) = self_type_args
        && let RawGenericArgs::AngleBracketed { args } = args.as_ref()
    {
        let mut type_arg_index = 0;
        for arg in args {
            if let RawGenericArg::Type(RawType::Generic(name)) = arg {
                if type_param_names.contains(&name.as_str()) {
                    // Map the generic param to a placeholder type
                    bindings.insert(
                        name.clone(),
                        ResolvedType::Named(SemanticNamedType {
                            name: name.clone(),
                            id: SymbolId::stdlib_placeholder(),
                            module: module_id,
                        }),
                    );
                }
                type_arg_index += 1;
            } else if let RawGenericArg::Type(ty) = arg {
                // Concrete type argument - convert it
                if let Some(param_name) = type_param_names.get(type_arg_index) {
                    bindings.insert(
                        (*param_name).to_string(),
                        convert_raw_type_to_resolved(ty, module_id),
                    );
                }
                type_arg_index += 1;
            }
        }
    }

    bindings
}
