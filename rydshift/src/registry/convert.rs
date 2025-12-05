//! Conversion from raw rustdoc JSON types to registry types.

use super::parser::*;
use super::types::*;
use super::{RegistryError, TypeRegistry};
use std::collections::HashMap;

impl TypeRegistry {
    /// Create a registry from parsed rustdoc JSON
    pub fn from_rustdoc(json: RustdocJson) -> Result<Self, RegistryError> {
        let mut registry = Self::new();

        // First pass: register all items by ID and build path index
        for (id, raw_item) in &json.index {
            let item_id = ItemId(id.clone());

            // Get path from paths map
            let path = json
                .paths
                .get(id)
                .map(|p| p.path.clone())
                .unwrap_or_default();

            if let Some(item) = convert_item(raw_item, &path, &json) {
                let full_path = path.join("::");

                // Register by ID
                registry.items.insert(item_id.clone(), item);

                // Register by path
                if !full_path.is_empty() {
                    registry.by_path.insert(full_path.clone(), item_id.clone());
                }

                // Register by simple name
                if let Some(name) = &raw_item.name {
                    registry
                        .by_simple_name
                        .entry(name.clone())
                        .or_default()
                        .push(item_id.clone());
                }
            }
        }

        // Register crate root
        if let Some(root_item) = json.index.get(&json.root)
            && let Some(name) = &root_item.name
        {
            registry
                .crates
                .insert(name.clone(), ItemId(json.root.clone()));
        }

        // Second pass: build trait implementation index
        registry.build_impl_index(&json);

        Ok(registry)
    }

    /// Build the trait implementation index
    fn build_impl_index(&mut self, json: &RustdocJson) {
        for raw_item in json.index.values() {
            if let RawItemKind::Impl(impl_raw) = &raw_item.inner {
                // Only index trait impls (not inherent impls)
                if let Some(trait_path) = &impl_raw.trait_ {
                    let type_path = convert_type_to_path(&impl_raw.for_);
                    let trait_path_str = trait_path.path.clone();

                    if let Some(type_path_str) = type_path {
                        let impl_info = ImplInfo {
                            trait_name: trait_path_str.clone(),
                            associated_types: extract_associated_types(impl_raw, json),
                            generic_param_indices: extract_generic_param_indices(impl_raw),
                        };

                        self.trait_impls
                            .insert((type_path_str, trait_path_str), impl_info);
                    }
                }
            }
        }
    }
}

/// Convert a raw item to a registry item
fn convert_item(raw: &RawItem, path: &[String], json: &RustdocJson) -> Option<RegistryItem> {
    match &raw.inner {
        RawItemKind::Struct(s) => Some(RegistryItem::Struct(convert_struct(raw, s, path, json))),
        RawItemKind::Enum(e) => Some(RegistryItem::Enum(convert_enum(raw, e, path, json))),
        RawItemKind::Trait(t) => Some(RegistryItem::Trait(convert_trait(raw, t, path, json))),
        RawItemKind::Function(f) | RawItemKind::Method(f) => {
            Some(RegistryItem::Function(convert_function(raw, f, path)))
        }
        RawItemKind::Impl(i) => Some(RegistryItem::Impl(convert_impl(i, json))),
        RawItemKind::TypeAlias(ta) => {
            Some(RegistryItem::TypeAlias(convert_type_alias(raw, ta, path)))
        }
        RawItemKind::Module(m) => Some(RegistryItem::Module(convert_module(raw, m, path))),
        RawItemKind::Constant(c) => Some(RegistryItem::Constant(convert_constant(raw, c, path))),
        _ => None,
    }
}

fn convert_struct(raw: &RawItem, s: &RawStruct, path: &[String], json: &RustdocJson) -> StructDef {
    let (kind, fields) = match &s.kind {
        RawStructKind::Unit => (StructKind::Unit, vec![]),
        RawStructKind::Tuple { fields } => {
            let field_defs: Vec<FieldDef> = fields
                .iter()
                .enumerate()
                .filter_map(|(idx, field_id)| {
                    field_id.as_ref().and_then(|id| {
                        json.index.get(id).map(|item| {
                            let ty = if let RawItemKind::StructField(ty) = &item.inner {
                                convert_type(ty)
                            } else {
                                TypeRef::Unknown
                            };
                            FieldDef {
                                name: None,
                                index: idx,
                                ty,
                            }
                        })
                    })
                })
                .collect();
            (StructKind::Tuple, field_defs)
        }
        RawStructKind::Plain { fields } => {
            let field_defs: Vec<FieldDef> = fields
                .iter()
                .enumerate()
                .filter_map(|(idx, field_id)| {
                    json.index.get(field_id).map(|item| {
                        let ty = if let RawItemKind::StructField(ty) = &item.inner {
                            convert_type(ty)
                        } else {
                            TypeRef::Unknown
                        };
                        FieldDef {
                            name: item.name.clone(),
                            index: idx,
                            ty,
                        }
                    })
                })
                .collect();
            (StructKind::Plain, field_defs)
        }
    };

    StructDef {
        name: raw.name.clone().unwrap_or_default(),
        path: path.to_vec(),
        generics: convert_generics(&s.generics),
        fields,
        kind,
    }
}

fn convert_enum(raw: &RawItem, e: &RawEnum, path: &[String], json: &RustdocJson) -> EnumDef {
    let variants: Vec<VariantDef> = e
        .variants
        .iter()
        .filter_map(|variant_id| {
            json.index.get(variant_id).map(|item| {
                let kind = if let RawItemKind::Variant(v) = &item.inner {
                    match v {
                        RawVariant::Plain => VariantKind::Unit,
                        RawVariant::Tuple { fields } => {
                            let types: Vec<TypeRef> = fields
                                .iter()
                                .filter_map(|field_id| {
                                    field_id.as_ref().and_then(|id| {
                                        json.index.get(id).and_then(|f| {
                                            if let RawItemKind::StructField(ty) = &f.inner {
                                                Some(convert_type(ty))
                                            } else {
                                                None
                                            }
                                        })
                                    })
                                })
                                .collect();
                            VariantKind::Tuple(types)
                        }
                        RawVariant::Struct { fields } => {
                            let field_defs: Vec<FieldDef> = fields
                                .iter()
                                .enumerate()
                                .filter_map(|(idx, field_id)| {
                                    json.index.get(field_id).map(|f| {
                                        let ty = if let RawItemKind::StructField(ty) = &f.inner {
                                            convert_type(ty)
                                        } else {
                                            TypeRef::Unknown
                                        };
                                        FieldDef {
                                            name: f.name.clone(),
                                            index: idx,
                                            ty,
                                        }
                                    })
                                })
                                .collect();
                            VariantKind::Struct(field_defs)
                        }
                    }
                } else {
                    VariantKind::Unit
                };

                VariantDef {
                    name: item.name.clone().unwrap_or_default(),
                    kind,
                }
            })
        })
        .collect();

    EnumDef {
        name: raw.name.clone().unwrap_or_default(),
        path: path.to_vec(),
        generics: convert_generics(&e.generics),
        variants,
    }
}

fn convert_trait(raw: &RawItem, t: &RawTrait, path: &[String], json: &RustdocJson) -> TraitDef {
    let supertraits: Vec<TypeRef> = t
        .bounds
        .iter()
        .filter_map(|bound| {
            if let RawGenericBound::TraitBound { trait_, .. } = bound {
                Some(TypeRef::Named {
                    path: vec![trait_.path.clone()],
                    args: convert_generic_args_opt(&trait_.args),
                })
            } else {
                None
            }
        })
        .collect();

    let methods: Vec<MethodSig> = t
        .items
        .iter()
        .filter_map(|item_id| {
            json.index.get(item_id).and_then(|item| {
                if let RawItemKind::Function(f) | RawItemKind::Method(f) = &item.inner {
                    Some(convert_method_sig(item, f))
                } else {
                    None
                }
            })
        })
        .collect();

    let associated_types: Vec<AssociatedTypeDef> = t
        .items
        .iter()
        .filter_map(|item_id| {
            json.index.get(item_id).and_then(|item| {
                if let RawItemKind::AssocType(at) = &item.inner {
                    Some(AssociatedTypeDef {
                        name: item.name.clone().unwrap_or_default(),
                        bounds: at.bounds.iter().filter_map(convert_bound_to_type).collect(),
                        default: at.type_.as_ref().map(convert_type),
                    })
                } else {
                    None
                }
            })
        })
        .collect();

    TraitDef {
        name: raw.name.clone().unwrap_or_default(),
        path: path.to_vec(),
        generics: convert_generics(&t.generics),
        supertraits,
        methods,
        associated_types,
    }
}

fn convert_function(raw: &RawItem, f: &RawFunction, path: &[String]) -> FunctionDef {
    FunctionDef {
        name: raw.name.clone().unwrap_or_default(),
        path: path.to_vec(),
        sig: convert_method_sig(raw, f),
    }
}

fn convert_method_sig(raw: &RawItem, f: &RawFunction) -> MethodSig {
    let (has_self, self_kind) = detect_self_param(&f.sig.inputs);

    let inputs: Vec<(String, TypeRef)> = f
        .sig
        .inputs
        .iter()
        .filter(|(name, _)| name != "self")
        .map(|(name, ty)| (name.clone(), convert_type(ty)))
        .collect();

    MethodSig {
        name: raw.name.clone().unwrap_or_default(),
        generics: convert_generics(&f.generics),
        inputs,
        output: f
            .sig
            .output
            .as_ref()
            .map(convert_type)
            .unwrap_or(TypeRef::Unit),
        has_self,
        self_kind,
    }
}

fn detect_self_param(inputs: &[(String, RawType)]) -> (bool, SelfKind) {
    for (name, ty) in inputs {
        if name == "self" {
            return match ty {
                RawType::BorrowedRef {
                    is_mutable: false, ..
                } => (true, SelfKind::Ref),
                RawType::BorrowedRef {
                    is_mutable: true, ..
                } => (true, SelfKind::RefMut),
                RawType::Generic(s) if s == "Self" => (true, SelfKind::Value),
                _ => (true, SelfKind::Value),
            };
        }
    }
    (false, SelfKind::None)
}

fn convert_impl(i: &RawImpl, json: &RustdocJson) -> ImplDef {
    let methods: Vec<MethodSig> = i
        .items
        .iter()
        .filter_map(|item_id| {
            json.index.get(item_id).and_then(|item| {
                if let RawItemKind::Function(f) | RawItemKind::Method(f) = &item.inner {
                    Some(convert_method_sig(item, f))
                } else {
                    None
                }
            })
        })
        .collect();

    let associated_types: Vec<(String, TypeRef)> = i
        .items
        .iter()
        .filter_map(|item_id| {
            json.index.get(item_id).and_then(|item| {
                if let RawItemKind::AssocType(at) = &item.inner {
                    at.type_
                        .as_ref()
                        .map(|ty| (item.name.clone().unwrap_or_default(), convert_type(ty)))
                } else {
                    None
                }
            })
        })
        .collect();

    ImplDef {
        generics: convert_generics(&i.generics),
        self_ty: convert_type(&i.for_),
        trait_: i.trait_.as_ref().map(|t| TypeRef::Named {
            path: vec![t.path.clone()],
            args: convert_generic_args_opt(&t.args),
        }),
        methods,
        associated_types,
    }
}

fn convert_type_alias(raw: &RawItem, ta: &RawTypeAlias, path: &[String]) -> TypeAliasDef {
    TypeAliasDef {
        name: raw.name.clone().unwrap_or_default(),
        path: path.to_vec(),
        generics: convert_generics(&ta.generics),
        target: convert_type(&ta.type_),
    }
}

fn convert_module(raw: &RawItem, m: &RawModule, path: &[String]) -> ModuleDef {
    ModuleDef {
        name: raw.name.clone().unwrap_or_default(),
        path: path.to_vec(),
        items: m.items.iter().map(|id| ItemId(id.clone())).collect(),
    }
}

fn convert_constant(raw: &RawItem, c: &RawConstant, path: &[String]) -> ConstantDef {
    ConstantDef {
        name: raw.name.clone().unwrap_or_default(),
        path: path.to_vec(),
        ty: convert_type(&c.type_),
        value: c.const_.value.clone(),
    }
}

fn convert_generics(g: &RawGenerics) -> GenericsDef {
    GenericsDef {
        params: g.params.iter().map(convert_generic_param).collect(),
        where_clauses: g
            .where_predicates
            .iter()
            .filter_map(convert_where_predicate)
            .collect(),
    }
}

fn convert_generic_param(p: &RawGenericParam) -> GenericParamDef {
    let kind = match &p.kind {
        RawGenericParamKind::Lifetime { .. } => GenericParamKind::Lifetime,
        RawGenericParamKind::Type { bounds, .. } => GenericParamKind::Type {
            bounds: bounds.iter().filter_map(convert_bound_to_type).collect(),
        },
        RawGenericParamKind::Const { type_, .. } => GenericParamKind::Const {
            ty: convert_type(type_),
        },
    };

    GenericParamDef {
        name: p.name.clone(),
        kind,
    }
}

fn convert_where_predicate(p: &RawWherePredicate) -> Option<WherePredicate> {
    match p {
        RawWherePredicate::Bound { type_, bounds, .. } => Some(WherePredicate {
            ty: convert_type(type_),
            bounds: bounds.iter().filter_map(convert_bound_to_type).collect(),
        }),
        _ => None,
    }
}

fn convert_bound_to_type(bound: &RawGenericBound) -> Option<TypeRef> {
    match bound {
        RawGenericBound::TraitBound { trait_, .. } => Some(TypeRef::Named {
            path: vec![trait_.path.clone()],
            args: convert_generic_args_opt(&trait_.args),
        }),
        _ => None,
    }
}

/// Convert a raw type to a TypeRef
pub fn convert_type(raw: &RawType) -> TypeRef {
    match raw {
        RawType::ResolvedPath { path, args, .. } => TypeRef::Named {
            path: vec![path.clone()],
            args: args
                .as_ref()
                .map(|a| convert_generic_args(a))
                .unwrap_or_default(),
        },
        RawType::Generic(name) => TypeRef::Generic(name.clone()),
        RawType::Primitive(name) => convert_primitive(name),
        RawType::Tuple(types) => {
            if types.is_empty() {
                TypeRef::Unit
            } else {
                TypeRef::Tuple(types.iter().map(convert_type).collect())
            }
        }
        RawType::Slice(inner) => TypeRef::Slice(Box::new(convert_type(inner))),
        RawType::Array { type_, len } => TypeRef::Array {
            inner: Box::new(convert_type(type_)),
            len: len.parse().unwrap_or(0),
        },
        RawType::BorrowedRef {
            lifetime,
            is_mutable,
            type_,
        } => TypeRef::Ref {
            mutable: *is_mutable,
            lifetime: lifetime.clone(),
            inner: Box::new(convert_type(type_)),
        },
        RawType::RawPointer { is_mutable, type_ } => TypeRef::RawPointer {
            mutable: *is_mutable,
            inner: Box::new(convert_type(type_)),
        },
        RawType::FunctionPointer(fp) => TypeRef::FnPointer {
            inputs: fp
                .sig
                .inputs
                .iter()
                .map(|(_, ty)| convert_type(ty))
                .collect(),
            output: Box::new(
                fp.sig
                    .output
                    .as_ref()
                    .map(convert_type)
                    .unwrap_or(TypeRef::Unit),
            ),
        },
        RawType::DynTrait { traits, .. } => {
            let bounds: Vec<TypeRef> = traits
                .iter()
                .map(|t| TypeRef::Named {
                    path: vec![t.trait_.path.clone()],
                    args: convert_generic_args_opt(&t.trait_.args),
                })
                .collect();
            TypeRef::DynTrait(bounds)
        }
        RawType::ImplTrait(bounds) => {
            TypeRef::ImplTrait(bounds.iter().filter_map(convert_bound_to_type).collect())
        }
        RawType::QualifiedPath {
            name,
            self_type,
            trait_,
            ..
        } => TypeRef::QualifiedPath {
            self_ty: Box::new(convert_type(self_type)),
            trait_: trait_.as_ref().map(|t| {
                Box::new(TypeRef::Named {
                    path: vec![t.path.clone()],
                    args: convert_generic_args_opt(&t.args),
                })
            }),
            name: name.clone(),
        },
        RawType::Infer => TypeRef::Infer,
        RawType::Pat { type_, .. } => convert_type(type_),
    }
}

fn convert_primitive(name: &str) -> TypeRef {
    let prim = match name {
        "bool" => PrimitiveTypeRef::Bool,
        "char" => PrimitiveTypeRef::Char,
        "str" => PrimitiveTypeRef::Str,
        "u8" => PrimitiveTypeRef::U8,
        "u16" => PrimitiveTypeRef::U16,
        "u32" => PrimitiveTypeRef::U32,
        "u64" => PrimitiveTypeRef::U64,
        "u128" => PrimitiveTypeRef::U128,
        "usize" => PrimitiveTypeRef::Usize,
        "i8" => PrimitiveTypeRef::I8,
        "i16" => PrimitiveTypeRef::I16,
        "i32" => PrimitiveTypeRef::I32,
        "i64" => PrimitiveTypeRef::I64,
        "i128" => PrimitiveTypeRef::I128,
        "isize" => PrimitiveTypeRef::Isize,
        "f32" => PrimitiveTypeRef::F32,
        "f64" => PrimitiveTypeRef::F64,
        _ => return TypeRef::Unknown,
    };
    TypeRef::Primitive(prim)
}

fn convert_generic_args(args: &RawGenericArgs) -> Vec<TypeRef> {
    match args {
        RawGenericArgs::AngleBracketed { args } => args
            .iter()
            .filter_map(|arg| match arg {
                RawGenericArg::Type(ty) => Some(convert_type(ty)),
                _ => None,
            })
            .collect(),
        RawGenericArgs::Parenthesized { inputs, output } => {
            // For Fn traits, we could represent this differently
            // For now, just return input types
            let mut types: Vec<TypeRef> = inputs.iter().map(convert_type).collect();
            if let Some(out) = output {
                types.push(convert_type(out));
            }
            types
        }
    }
}

fn convert_generic_args_opt(args: &Option<RawGenericArgs>) -> Vec<TypeRef> {
    args.as_ref().map(convert_generic_args).unwrap_or_default()
}

/// Extract the path string from a type (for impl indexing)
fn convert_type_to_path(ty: &RawType) -> Option<String> {
    match ty {
        RawType::ResolvedPath { path, .. } => Some(path.clone()),
        RawType::Primitive(name) => Some(name.clone()),
        _ => None,
    }
}

/// Extract associated types from an impl block
fn extract_associated_types(impl_raw: &RawImpl, json: &RustdocJson) -> HashMap<String, TypeRef> {
    let mut result = HashMap::new();

    for item_id in &impl_raw.items {
        if let Some(item) = json.index.get(item_id)
            && let RawItemKind::AssocType(at) = &item.inner
            && let Some(ty) = &at.type_
            && let Some(name) = &item.name
        {
            result.insert(name.clone(), convert_type(ty));
        }
    }

    result
}

/// Extract generic parameter indices from an impl block.
///
/// For `impl<T> Iterator for Vec<T>`, this returns {"T" => 0}.
/// For `impl<K, V> IntoIterator for HashMap<K, V>`, this returns {"K" => 0, "V" => 1}.
///
/// This maps the impl's generic type parameters to their position in the self type's
/// generic arguments, enabling proper substitution when resolving method signatures.
fn extract_generic_param_indices(impl_raw: &RawImpl) -> HashMap<String, usize> {
    let mut result = HashMap::new();

    // Get the type params from the impl's generics (skip lifetimes and consts)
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

    if let Some(args) = self_type_args {
        if let RawGenericArgs::AngleBracketed { args } = args.as_ref() {
            // Track type argument index (skip lifetimes)
            let mut type_arg_index = 0;
            for arg in args {
                if let RawGenericArg::Type(RawType::Generic(name)) = arg {
                    // If this generic name is one of our type params, record its index
                    if type_param_names.contains(&name.as_str()) {
                        result.insert(name.clone(), type_arg_index);
                    }
                    type_arg_index += 1;
                } else if matches!(arg, RawGenericArg::Type(_)) {
                    // Non-generic type argument still counts for indexing
                    type_arg_index += 1;
                }
                // Skip lifetimes and consts for indexing purposes
            }
        }
    }

    result
}
