//! Conversion from raw rustdoc JSON types to semantic types.
//!
//! This module handles converting rustdoc JSON directly to SymbolInfo for
//! storage in the SurrealDB-backed symbol database.

use super::parser::*;
use super::{
    EnumVariant, FunctionType, GenericParam, GenericParamDef, GenericType, ImplInfo, ModuleId,
    NamedType, PrimitiveType, ReferenceType, ResolvedType, StructKind, SymbolId, SymbolInfo,
};
use super::{RegistryError, simple_path_name};
use indexmap::IndexMap;
use std::collections::HashMap;

/// A symbol entry: (full_path, simple_name, SymbolInfo)
pub type SymbolEntry = (String, String, SymbolInfo);

/// A trait impl entry: (type_path, trait_path, ImplInfo)
pub type ImplEntry = (String, String, ImplInfo);

/// A blanket impl entry: (impl_trait, bound_trait)
/// e.g. impl<T: Display> ToString for T → ("ToString", "Display")
pub type BlanketImplEntry = (String, String);

/// Symbols and implementations converted from one crate's rustdoc JSON.
pub struct ConvertedCrate {
    /// (full_path, simple_name, SymbolInfo) for all symbols
    pub symbols: Vec<SymbolEntry>,
    /// (type_path, trait_path, ImplInfo) for all trait implementations
    pub impls: Vec<ImplEntry>,
    /// (impl_trait, bound_trait) for all blanket implementations
    pub blanket_impls: Vec<BlanketImplEntry>,
}

/// Convert rustdoc JSON directly to SymbolInfo, ImplInfo, and BlanketImpl collections.
pub fn from_rustdoc_to_symbols(json: &RustdocJson) -> Result<ConvertedCrate, RegistryError> {
    let module_id = ModuleId::default(); // Standard library module ID
    let mut symbols = Vec::new();
    let mut impls = Vec::new();
    let mut blanket_impls = Vec::new();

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
        if let Some(impl_raw) = raw_item.inner.as_impl() {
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

            // Extract blanket impls: impl<T: Bound> Trait for T
            if impl_raw.blanket_impl.is_some()
                && let Some(trait_ref) = &impl_raw.trait_
            {
                for bound in extract_blanket_bounds(&impl_raw.generics) {
                    blanket_impls.push((trait_ref.path.clone(), bound));
                }
            }
        }
    }

    Ok(ConvertedCrate {
        symbols,
        impls,
        blanket_impls,
    })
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
            && let Some(f) = item.inner.as_function()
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
                is_async: f.header.as_ref().is_some_and(|header| header.is_async),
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
            let named = NamedType {
                name: simple_path_name(path).to_string(),
                id: SymbolId::stdlib_placeholder(),
                module: module_id,
            };

            match args {
                Some(args) => {
                    let params = convert_raw_generic_args_to_semantic_params(args, module_id);
                    if params.is_empty() {
                        ResolvedType::Named(named)
                    } else {
                        ResolvedType::Generic(GenericType {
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
            ResolvedType::Named(NamedType {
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
        } => ResolvedType::Reference(ReferenceType {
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

            ResolvedType::Function(FunctionType {
                param_names,
                param_types,
                return_type: Box::new(return_type),
            })
        }

        RawType::RawPointer { type_, .. } => {
            // Raw pointers are treated as references in our IR (we don't distinguish)
            ResolvedType::Reference(ReferenceType {
                element_type: Box::new(convert_raw_type_to_resolved(type_, module_id)),
                is_mutable: true, // Assume mutable for raw pointers
                lifetime: None,
            })
        }

        RawType::DynTrait { traits, .. } => {
            // For dyn traits, use the first trait as the main type
            if let Some(first) = traits.first() {
                let named = NamedType {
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
                let named = NamedType {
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
        "bool" => PrimitiveType::Bool,
        "char" => PrimitiveType::Char,
        "str" => PrimitiveType::String,
        // Integer types map to Number (JS) or BigInt (for large integers)
        "u8" | "u16" | "u32" | "i8" | "i16" | "i32" | "usize" | "isize" | "f32" | "f64" => {
            PrimitiveType::Number
        }
        "u64" | "u128" | "i64" | "i128" => PrimitiveType::BigInt,
        _ => return ResolvedType::Unknown,
    };
    ResolvedType::Primitive(prim)
}

/// Convert RawGenericArgs to Vec<GenericParam>.
fn convert_raw_generic_args_to_semantic_params(
    args: &RawGenericArgs,
    module_id: ModuleId,
) -> Vec<GenericParam> {
    match args {
        RawGenericArgs::AngleBracketed { args } => args
            .iter()
            .filter_map(|arg| match arg {
                RawGenericArg::Type(ty) => Some(GenericParam::Type(convert_raw_type_to_resolved(
                    ty, module_id,
                ))),
                RawGenericArg::Lifetime(lt) => Some(GenericParam::Lifetime(lt.clone())),
                RawGenericArg::Const(c) => c
                    .value
                    .as_ref()
                    .and_then(|v| v.parse::<u64>().ok().map(GenericParam::Const)),
                RawGenericArg::Infer => None,
            })
            .collect(),
        RawGenericArgs::Parenthesized { inputs, output } => {
            // For Fn traits - collect input types, output is separate
            let mut params: Vec<GenericParam> = inputs
                .iter()
                .map(|t| GenericParam::Type(convert_raw_type_to_resolved(t, module_id)))
                .collect();
            if let Some(out) = output {
                params.push(GenericParam::Type(convert_raw_type_to_resolved(
                    out, module_id,
                )));
            }
            params
        }
    }
}

/// Convert RawGenerics to Vec<GenericParamDef> for SymbolInfo.
pub fn convert_raw_generics_to_semantic_param_defs(
    generics: &RawGenerics,
    module_id: ModuleId,
) -> Vec<GenericParamDef> {
    generics
        .params
        .iter()
        .filter_map(|p| match &p.kind {
            RawGenericParamKind::Type { bounds, .. } => {
                let resolved_bounds: Vec<ResolvedType> = bounds
                    .iter()
                    .filter_map(|b| match b {
                        RawGenericBound::TraitBound { trait_, .. } => {
                            Some(ResolvedType::Named(NamedType {
                                name: trait_.path.clone(),
                                id: SymbolId::stdlib_placeholder(),
                                module: module_id,
                            }))
                        }
                        _ => None,
                    })
                    .collect();
                Some(GenericParamDef {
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
    if let Some(s) = raw.inner.as_struct() {
        Some(convert_struct_to_symbol_info(raw, s, json, module_id))
    } else if let Some(e) = raw.inner.as_enum() {
        Some(convert_enum_to_symbol_info(raw, e, json, module_id))
    } else if let Some(t) = raw.inner.as_trait() {
        Some(convert_trait_to_symbol_info(raw, t, path, json, module_id))
    } else if let Some(f) = raw.inner.as_function() {
        Some(convert_function_to_symbol_info(raw, f, module_id))
    } else if let Some(c) = raw.inner.as_constant() {
        Some(convert_constant_to_symbol_info(raw, c, module_id))
    } else if let Some(ta) = raw.inner.as_type_alias() {
        Some(convert_type_alias_to_symbol_info(raw, ta, module_id))
    } else if raw.inner.as_module().is_some() {
        // Modules are represented as part of the path hierarchy, not as symbols
        None
    } else {
        None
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
        RawStructKind::Unit(_) => (StructKind::Unit, vec![]),
        RawStructKind::Tuple { tuple: fields } => {
            let field_defs: Vec<(String, ResolvedType)> = fields
                .iter()
                .enumerate()
                .filter_map(|(idx, field_id)| {
                    field_id.as_ref().and_then(|id| {
                        json.index.get(id).map(|item| {
                            let ty = if let Some(raw_ty) = item.inner.as_struct_field() {
                                convert_raw_type_to_resolved(raw_ty, module_id)
                            } else {
                                ResolvedType::Unknown
                            };
                            (idx.to_string(), ty)
                        })
                    })
                })
                .collect();
            (StructKind::Tuple, field_defs)
        }
        RawStructKind::Plain { plain } => {
            let fields = &plain.fields;
            let field_defs: Vec<(String, ResolvedType)> = fields
                .iter()
                .filter_map(|field_id| {
                    json.index.get(field_id).map(|item| {
                        let ty = if let Some(raw_ty) = item.inner.as_struct_field() {
                            convert_raw_type_to_resolved(raw_ty, module_id)
                        } else {
                            ResolvedType::Unknown
                        };
                        let name = item.name.clone().unwrap_or_default();
                        (name, ty)
                    })
                })
                .collect();
            (StructKind::Plain, field_defs)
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
    let variants: IndexMap<String, EnumVariant> = e
        .variants
        .iter()
        .filter_map(|variant_id| {
            json.index.get(variant_id).map(|item| {
                let name = item.name.clone().unwrap_or_default();
                let variant = if let Some(v) = item.inner.as_variant() {
                    match &v.kind {
                        RawVariantKind::Plain(_) => EnumVariant::Unit,
                        RawVariantKind::Tuple { tuple: fields } => {
                            let types: Vec<ResolvedType> = fields
                                .iter()
                                .filter_map(|field_id| {
                                    field_id.as_ref().and_then(|id| {
                                        json.index.get(id).and_then(|f| {
                                            f.inner.as_struct_field().map(|raw_ty| {
                                                convert_raw_type_to_resolved(raw_ty, module_id)
                                            })
                                        })
                                    })
                                })
                                .collect();
                            EnumVariant::Tuple(types)
                        }
                        RawVariantKind::Struct { fields } => {
                            let field_defs: Vec<(String, ResolvedType)> = fields
                                .fields
                                .iter()
                                .filter_map(|field_id| {
                                    json.index.get(field_id).map(|f| {
                                        let ty = if let Some(raw_ty) = f.inner.as_struct_field() {
                                            convert_raw_type_to_resolved(raw_ty, module_id)
                                        } else {
                                            ResolvedType::Unknown
                                        };
                                        (f.name.clone().unwrap_or_default(), ty)
                                    })
                                })
                                .collect();
                            EnumVariant::Struct(field_defs)
                        }
                    }
                } else {
                    EnumVariant::Unit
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
                Some(ResolvedType::Named(NamedType {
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
                if item.inner.is_assoc_type() {
                    item.name.clone()
                } else {
                    None
                }
            })
        })
        .collect();

    // Extract method signatures
    let method_signatures: HashMap<String, FunctionType> = t
        .items
        .iter()
        .filter_map(|item_id| {
            json.index.get(item_id).and_then(|item| {
                if let Some(f) = item.inner.as_function() {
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
        is_async: f.header.as_ref().is_some_and(|header| header.is_async),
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

/// Convert a RawFunction signature to FunctionType.
fn convert_raw_function_to_semantic_type(f: &RawFunction, module_id: ModuleId) -> FunctionType {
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

    FunctionType {
        param_names,
        param_types,
        return_type: Box::new(return_type),
    }
}

// ============================================================================
// Phase 4.3: Extract ImplInfo for semantic module
// ============================================================================

/// Extract ImplInfo from a RawImpl for trait implementations.
///
/// Returns (type_path, trait_path, impl_info) if this is a trait impl,
/// or None for inherent impls.
pub fn extract_semantic_impl_info(
    impl_raw: &RawImpl,
    json: &RustdocJson,
    module_id: ModuleId,
) -> Option<(String, String, ImplInfo)> {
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
                if let Some(at) = item.inner.as_assoc_type() {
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
        ImplInfo {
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
                        ResolvedType::Named(NamedType {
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

/// Extract bound trait paths from a blanket impl's generics.
///
/// For `impl<T: Display + Debug> Trait for T`, returns `["Display", "Debug"]`.
/// In real rustdoc JSON (v57+), bounds are usually emitted as `where_predicates`
/// (e.g. `where T: Display`) rather than inline on the type param, so we read
/// from both locations.
fn extract_blanket_bounds(generics: &RawGenerics) -> Vec<String> {
    let mut bounds = Vec::new();

    // Inline bounds on type params: `impl<T: Display> ...`
    for param in &generics.params {
        if let RawGenericParamKind::Type {
            bounds: type_bounds,
            ..
        } = &param.kind
        {
            collect_trait_bounds(type_bounds, &mut bounds);
        }
    }

    // Where-clause bounds: `impl<T> ... where T: Display`
    // Real rustdoc emits blanket bounds here for nearly all real-world cases.
    for predicate in &generics.where_predicates {
        if let RawWherePredicate::Bound {
            type_: RawType::Generic(_),
            bounds: pred_bounds,
            ..
        } = predicate
        {
            collect_trait_bounds(pred_bounds, &mut bounds);
        }
    }

    bounds
}

fn collect_trait_bounds(bounds: &[RawGenericBound], out: &mut Vec<String>) {
    for bound in bounds {
        if let RawGenericBound::TraitBound {
            trait_, modifier, ..
        } = bound
        {
            // Skip `?Sized` and other "maybe" bounds — they aren't real
            // trait obligations and would never expose methods.
            if modifier == "maybe" {
                continue;
            }
            out.push(trait_.path.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolved_path_uses_simple_name() {
        let raw: RawType = serde_json::from_str(
            r#"{"resolved_path": {"path": "result::Result", "id": 1, "args": null}}"#,
        )
        .expect("resolved path parses");
        match convert_raw_type_to_resolved(&raw, ModuleId::default()) {
            ResolvedType::Named(named) => assert_eq!(named.name, "Result"),
            other => panic!("expected a named type, got {other:?}"),
        }
    }

    /// Real rustdoc JSON (v57+) emits blanket bounds in `where_predicates`,
    /// not on the type param itself. Verifies that we read both locations
    /// so the synthesized `impl<T: Display> ToString for T` shows up.
    #[test]
    fn test_blanket_bounds_extracted_from_real_std() {
        let json_path = crate::registry::stdlib::rustdoc_json_dir().join("std.json");
        let json = RustdocJson::from_file(&json_path)
            .unwrap_or_else(|error| panic!("Failed to parse {}: {error}", json_path.display()));
        let blanket_impls = from_rustdoc_to_symbols(&json)
            .expect("convert std.json")
            .blanket_impls;

        assert!(
            !blanket_impls.is_empty(),
            "expected blanket impls from std.json, got 0"
        );

        // ToString must have a Display bound — this is the canonical case.
        let to_string_display = blanket_impls
            .iter()
            .any(|(impl_trait, bound_trait)| impl_trait == "ToString" && bound_trait == "Display");
        assert!(
            to_string_display,
            "expected (ToString, Display) blanket impl, got: {:?}",
            blanket_impls
                .iter()
                .filter(|(impl_trait, _)| impl_trait == "ToString")
                .collect::<Vec<_>>()
        );
    }
}
