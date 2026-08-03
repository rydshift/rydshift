//! Rustdoc JSON parsing using serde.
//!
//! This module defines the raw serde types that match the rustdoc JSON format,
//! allowing deserialization from JSON files.
//!
//! Note: Many fields are parsed but not directly read. They are used by serde
//! for deserialization and may be needed for future features.

// Allow dead code - these structs/fields are used by serde for deserialization
// even if we don't directly access all fields in our code
#![allow(dead_code)]

use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

use super::RegistryError;

/// The root rustdoc JSON structure
#[derive(Debug, Deserialize)]
pub struct RustdocJson {
    /// Root item ID of the crate (integer in newer rustdoc versions)
    #[serde(deserialize_with = "deserialize_id")]
    pub root: String,
    /// Crate version if available
    pub crate_version: Option<String>,
    /// Whether private items are included
    pub includes_private: bool,
    /// Map of item ID to item definition
    pub index: HashMap<String, RawItem>,
    /// Map of item ID to path summary
    pub paths: HashMap<String, ItemPath>,
    /// External crate references (may be absent in newer formats)
    #[serde(default)]
    pub external_crates: HashMap<String, ExternalCrate>,
    /// Rustdoc JSON format version (may be absent in newer formats)
    #[serde(default)]
    pub format_version: u32,
}

/// Deserialize an ID that can be either a string or integer
fn deserialize_id<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::{self, Visitor};

    struct IdVisitor;

    impl<'de> Visitor<'de> for IdVisitor {
        type Value = String;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a string or integer")
        }

        fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
            Ok(v.to_string())
        }

        fn visit_string<E: de::Error>(self, v: String) -> Result<Self::Value, E> {
            Ok(v)
        }

        fn visit_u64<E: de::Error>(self, v: u64) -> Result<Self::Value, E> {
            Ok(v.to_string())
        }

        fn visit_i64<E: de::Error>(self, v: i64) -> Result<Self::Value, E> {
            Ok(v.to_string())
        }
    }

    deserializer.deserialize_any(IdVisitor)
}

/// Deserialize a Vec of IDs that can be either strings or integers
fn deserialize_id_vec<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::{self, SeqAccess, Visitor};

    struct IdVecVisitor;

    impl<'de> Visitor<'de> for IdVecVisitor {
        type Value = Vec<String>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a sequence of strings or integers")
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut vec = Vec::new();
            while let Some(value) = seq.next_element::<serde_json::Value>()? {
                let id = match value {
                    serde_json::Value::String(s) => s,
                    serde_json::Value::Number(n) => n.to_string(),
                    _ => return Err(de::Error::custom("expected string or integer")),
                };
                vec.push(id);
            }
            Ok(vec)
        }
    }

    deserializer.deserialize_seq(IdVecVisitor)
}

/// Deserialize an Option<String> ID that can be either a string or integer
fn deserialize_optional_id<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::{self, Visitor};

    struct OptionalIdVisitor;

    impl<'de> Visitor<'de> for OptionalIdVisitor {
        type Value = Option<String>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("null, a string, or an integer")
        }

        fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
            Ok(Some(v.to_string()))
        }

        fn visit_string<E: de::Error>(self, v: String) -> Result<Self::Value, E> {
            Ok(Some(v))
        }

        fn visit_u64<E: de::Error>(self, v: u64) -> Result<Self::Value, E> {
            Ok(Some(v.to_string()))
        }

        fn visit_i64<E: de::Error>(self, v: i64) -> Result<Self::Value, E> {
            Ok(Some(v.to_string()))
        }
    }

    deserializer.deserialize_any(OptionalIdVisitor)
}

/// Deserialize a Vec of Option<String> IDs
fn deserialize_optional_id_vec<'de, D>(deserializer: D) -> Result<Vec<Option<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::{self, SeqAccess, Visitor};

    struct OptionalIdVecVisitor;

    impl<'de> Visitor<'de> for OptionalIdVecVisitor {
        type Value = Vec<Option<String>>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("a sequence of nullable strings or integers")
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut vec = Vec::new();
            while let Some(value) = seq.next_element::<serde_json::Value>()? {
                let id = match value {
                    serde_json::Value::Null => None,
                    serde_json::Value::String(s) => Some(s),
                    serde_json::Value::Number(n) => Some(n.to_string()),
                    _ => return Err(de::Error::custom("expected null, string, or integer")),
                };
                vec.push(id);
            }
            Ok(vec)
        }
    }

    deserializer.deserialize_seq(OptionalIdVecVisitor)
}

/// Minimum supported rustdoc JSON format version
const MIN_FORMAT_VERSION: u32 = 28;
/// Maximum supported rustdoc JSON format version
const MAX_FORMAT_VERSION: u32 = 60;

impl RustdocJson {
    /// Load rustdoc JSON from a file
    pub fn from_file(path: &Path) -> Result<Self, RegistryError> {
        let file = std::fs::File::open(path)?;
        let reader = std::io::BufReader::new(file);
        let json: Self =
            serde_json::from_reader(reader).map_err(|e| RegistryError::Parse(e.to_string()))?;
        json.validate_format()?;
        Ok(json)
    }

    /// Parse rustdoc JSON from a string
    pub fn from_str(json: &str) -> Result<Self, RegistryError> {
        let parsed: Self =
            serde_json::from_str(json).map_err(|e| RegistryError::Parse(e.to_string()))?;
        parsed.validate_format()?;
        Ok(parsed)
    }

    /// Validate the format version is within supported range
    fn validate_format(&self) -> Result<(), RegistryError> {
        // format_version 0 means it was missing (newer format without version field)
        if self.format_version != 0
            && (self.format_version < MIN_FORMAT_VERSION
                || self.format_version > MAX_FORMAT_VERSION)
        {
            return Err(RegistryError::InvalidFormat {
                expected: MAX_FORMAT_VERSION,
                found: self.format_version,
            });
        }
        Ok(())
    }
}

/// Path summary for an item
#[derive(Debug, Deserialize)]
pub struct ItemPath {
    /// Crate ID this item belongs to
    pub crate_id: u32,
    /// Full path segments
    pub path: Vec<String>,
    /// Item kind
    pub kind: String,
}

/// External crate reference
#[derive(Debug, Deserialize)]
pub struct ExternalCrate {
    /// Crate name
    pub name: String,
    /// HTML root URL if available
    pub html_root_url: Option<String>,
}

/// A raw item from rustdoc JSON
#[derive(Debug, Deserialize)]
pub struct RawItem {
    /// Item ID (integer in newer rustdoc versions)
    #[serde(deserialize_with = "deserialize_id")]
    pub id: String,
    /// Crate ID this item belongs to
    pub crate_id: u32,
    /// Item name (None for impl blocks)
    pub name: Option<String>,
    /// Source span
    pub span: Option<Span>,
    /// Visibility
    pub visibility: RawVisibility,
    /// Documentation string
    pub docs: Option<String>,
    /// Attributes
    #[serde(default)]
    pub attrs: Vec<RawAttribute>,
    /// Item-specific data
    #[serde(deserialize_with = "deserialize_item_kind")]
    pub inner: RawItemKind,
}

/// Unit-like item kinds (`extern_type`, …) carry no payload, so rustdoc emits
/// them as a bare string rather than `{"kind": {...}}`. Map those to an empty
/// kind instead of failing the whole file — one unknown variant otherwise
/// discards the entire stdlib registry.
fn deserialize_item_kind<'de, D>(deserializer: D) -> Result<RawItemKind, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::Error;
    match serde_json::Value::deserialize(deserializer)? {
        serde_json::Value::String(_) => Ok(RawItemKind::default()),
        other => serde_json::from_value(other).map_err(D::Error::custom),
    }
}

/// Item attribute — can be a plain string or a tagged object.
/// We don't use attribute data, so we accept any shape.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum RawAttribute {
    String(String),
    Object(HashMap<String, serde_json::Value>),
}

/// Source span
#[derive(Debug, Deserialize)]
pub struct Span {
    pub filename: String,
    pub begin: (u32, u32),
    pub end: (u32, u32),
}

/// Visibility representation
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum RawVisibility {
    Simple(String),
    Restricted { restricted: RestrictedVisibility },
}

#[derive(Debug, Deserialize)]
pub struct RestrictedVisibility {
    #[serde(deserialize_with = "deserialize_id")]
    pub parent: String,
    pub path: String,
}

/// Item kind with inner data
/// New rustdoc format uses {"function": {...}} instead of {"kind": "function", "inner": {...}}
#[derive(Debug, Default, Deserialize)]
pub struct RawItemKind {
    #[serde(default)]
    pub module: Option<RawModule>,
    #[serde(default, rename = "struct")]
    pub struct_: Option<RawStruct>,
    #[serde(default)]
    pub struct_field: Option<RawType>,
    #[serde(default, rename = "enum")]
    pub enum_: Option<RawEnum>,
    #[serde(default)]
    pub variant: Option<RawVariant>,
    #[serde(default, rename = "trait")]
    pub trait_: Option<RawTrait>,
    #[serde(default)]
    pub function: Option<RawFunction>,
    #[serde(default)]
    pub method: Option<RawFunction>,
    #[serde(default, rename = "impl")]
    pub impl_: Option<RawImpl>,
    #[serde(default)]
    pub type_alias: Option<RawTypeAlias>,
    #[serde(default)]
    pub constant: Option<RawConstant>,
    #[serde(default, rename = "static")]
    pub static_: Option<RawStatic>,
    #[serde(default, rename = "use")]
    pub use_: Option<RawUse>,
    #[serde(default, rename = "macro")]
    pub macro_: Option<RawMacro>,
    #[serde(default)]
    pub assoc_type: Option<RawAssocType>,
    #[serde(default)]
    pub assoc_const: Option<RawAssocConst>,
    #[serde(default)]
    pub primitive: Option<RawPrimitive>,
    #[serde(default, rename = "union")]
    pub union_: Option<RawUnion>,
    #[serde(default)]
    pub proc_macro: Option<RawProcMacro>,
    #[serde(default)]
    pub trait_alias: Option<RawTraitAlias>,
}

impl RawItemKind {
    /// Get the item kind as a string
    pub fn kind_name(&self) -> &'static str {
        if self.module.is_some() {
            "module"
        } else if self.struct_.is_some() {
            "struct"
        } else if self.struct_field.is_some() {
            "struct_field"
        } else if self.enum_.is_some() {
            "enum"
        } else if self.variant.is_some() {
            "variant"
        } else if self.trait_.is_some() {
            "trait"
        } else if self.function.is_some() {
            "function"
        } else if self.method.is_some() {
            "method"
        } else if self.impl_.is_some() {
            "impl"
        } else if self.type_alias.is_some() {
            "type_alias"
        } else if self.constant.is_some() {
            "constant"
        } else if self.static_.is_some() {
            "static"
        } else if self.use_.is_some() {
            "use"
        } else if self.macro_.is_some() {
            "macro"
        } else if self.assoc_type.is_some() {
            "assoc_type"
        } else if self.assoc_const.is_some() {
            "assoc_const"
        } else if self.primitive.is_some() {
            "primitive"
        } else if self.union_.is_some() {
            "union"
        } else if self.proc_macro.is_some() {
            "proc_macro"
        } else if self.trait_alias.is_some() {
            "trait_alias"
        } else {
            "other"
        }
    }

    /// Get as impl if this is an impl block
    pub fn as_impl(&self) -> Option<&RawImpl> {
        self.impl_.as_ref()
    }

    /// Get as function (either function or method)
    pub fn as_function(&self) -> Option<&RawFunction> {
        self.function.as_ref().or(self.method.as_ref())
    }

    /// Get as struct
    pub fn as_struct(&self) -> Option<&RawStruct> {
        self.struct_.as_ref()
    }

    /// Get as enum
    pub fn as_enum(&self) -> Option<&RawEnum> {
        self.enum_.as_ref()
    }

    /// Get as trait
    pub fn as_trait(&self) -> Option<&RawTrait> {
        self.trait_.as_ref()
    }

    /// Get as constant
    pub fn as_constant(&self) -> Option<&RawConstant> {
        self.constant.as_ref()
    }

    /// Get as type alias
    pub fn as_type_alias(&self) -> Option<&RawTypeAlias> {
        self.type_alias.as_ref()
    }

    /// Get as module
    pub fn as_module(&self) -> Option<&RawModule> {
        self.module.as_ref()
    }

    /// Get as struct field type
    pub fn as_struct_field(&self) -> Option<&RawType> {
        self.struct_field.as_ref()
    }

    /// Get as variant
    pub fn as_variant(&self) -> Option<&RawVariant> {
        self.variant.as_ref()
    }

    /// Get as assoc type
    pub fn as_assoc_type(&self) -> Option<&RawAssocType> {
        self.assoc_type.as_ref()
    }

    /// Check if this is an assoc type
    pub fn is_assoc_type(&self) -> bool {
        self.assoc_type.is_some()
    }

    /// Get as union
    pub fn as_union(&self) -> Option<&RawUnion> {
        self.union_.as_ref()
    }

    /// Get as primitive
    pub fn as_primitive(&self) -> Option<&RawPrimitive> {
        self.primitive.as_ref()
    }
}

/// Module item
#[derive(Debug, Deserialize)]
pub struct RawModule {
    pub is_crate: bool,
    #[serde(default, deserialize_with = "deserialize_id_vec")]
    pub items: Vec<String>,
}

/// Struct item
#[derive(Debug, Deserialize)]
pub struct RawStruct {
    pub kind: RawStructKind,
    pub generics: RawGenerics,
    #[serde(default, deserialize_with = "deserialize_id_vec")]
    pub impls: Vec<String>,
}

/// Struct kind — in rustdoc JSON v57: `"unit"` is a string,
/// `{"tuple": [...]}` and `{"plain": {...}}` are externally tagged objects.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum RawStructKind {
    /// Unit struct: `"unit"`
    Unit(RawStructKindUnit),
    /// Tuple struct: `{"tuple": [id, id, ...]}`
    Tuple {
        #[serde(deserialize_with = "deserialize_optional_id_vec")]
        tuple: Vec<Option<String>>,
    },
    /// Plain struct: `{"plain": {"fields": [...], ...}}`
    Plain { plain: RawStructPlainFields },
}

/// Helper for deserializing `"unit"` string
#[derive(Debug, Deserialize)]
#[serde(try_from = "String")]
pub struct RawStructKindUnit;

impl TryFrom<String> for RawStructKindUnit {
    type Error = String;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        if s == "unit" {
            Ok(Self)
        } else {
            Err(format!("expected 'unit', got '{s}'"))
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct RawStructPlainFields {
    #[serde(deserialize_with = "deserialize_id_vec")]
    pub fields: Vec<String>,
    #[serde(default)]
    pub has_stripped_fields: bool,
}

/// Enum item
#[derive(Debug, Deserialize)]
pub struct RawEnum {
    pub generics: RawGenerics,
    #[serde(default, deserialize_with = "deserialize_id_vec")]
    pub variants: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_id_vec")]
    pub impls: Vec<String>,
}

/// Enum variant — wraps `kind` (mixed format) and optional `discriminant`
#[derive(Debug, Deserialize)]
pub struct RawVariant {
    pub kind: RawVariantKind,
    #[serde(default)]
    pub discriminant: Option<RawDiscriminant>,
}

#[derive(Debug, Deserialize)]
pub struct RawDiscriminant {
    pub expr: String,
    pub value: String,
}

/// Variant kind: `"plain"` is a string, `{"tuple": [...]}` and `{"struct": {...}}` are objects
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum RawVariantKind {
    Plain(RawVariantKindPlain),
    Tuple {
        #[serde(deserialize_with = "deserialize_optional_id_vec")]
        tuple: Vec<Option<String>>,
    },
    Struct {
        #[serde(rename = "struct")]
        fields: RawStructPlainFields,
    },
}

#[derive(Debug, Deserialize)]
#[serde(try_from = "String")]
pub struct RawVariantKindPlain;

impl TryFrom<String> for RawVariantKindPlain {
    type Error = String;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        if s == "plain" {
            Ok(Self)
        } else {
            Err(format!("expected 'plain', got '{s}'"))
        }
    }
}

/// Trait item
#[derive(Debug, Deserialize)]
pub struct RawTrait {
    pub is_auto: bool,
    pub is_unsafe: bool,
    #[serde(default)]
    pub is_dyn_compatible: bool,
    pub generics: RawGenerics,
    #[serde(default)]
    pub bounds: Vec<RawGenericBound>,
    #[serde(default, deserialize_with = "deserialize_id_vec")]
    pub items: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_id_vec")]
    pub implementations: Vec<String>,
}

/// Function/method item
#[derive(Debug, Deserialize)]
pub struct RawFunction {
    pub sig: RawFunctionSignature,
    pub generics: RawGenerics,
    #[serde(default)]
    pub has_body: bool,
    #[serde(default)]
    pub header: Option<RawFunctionHeader>,
}

#[derive(Debug, Deserialize)]
pub struct RawFunctionSignature {
    #[serde(default)]
    pub inputs: Vec<(String, RawType)>,
    pub output: Option<RawType>,
    pub is_c_variadic: bool,
}

/// Impl block
#[derive(Debug, Deserialize)]
pub struct RawImpl {
    pub is_unsafe: bool,
    pub generics: RawGenerics,
    #[serde(rename = "provided_trait_methods")]
    #[serde(default)]
    pub provided_trait_methods: Vec<String>,
    #[serde(rename = "trait")]
    pub trait_: Option<RawPath>,
    #[serde(rename = "for")]
    pub for_: RawType,
    #[serde(default, deserialize_with = "deserialize_id_vec")]
    pub items: Vec<String>,
    #[serde(alias = "negative")]
    pub is_negative: bool,
    #[serde(default)]
    pub is_synthetic: bool,
    #[serde(default)]
    pub blanket_impl: Option<RawType>,
}

/// Type alias
#[derive(Debug, Deserialize)]
pub struct RawTypeAlias {
    pub generics: RawGenerics,
    #[serde(rename = "type")]
    pub type_: RawType,
}

/// Constant
#[derive(Debug, Deserialize)]
pub struct RawConstant {
    #[serde(rename = "type")]
    pub type_: RawType,
    #[serde(rename = "const")]
    pub const_: RawConstantValue,
}

#[derive(Debug, Deserialize)]
pub struct RawConstantValue {
    pub value: Option<String>,
    pub is_literal: bool,
    pub expr: String,
}

/// Static
#[derive(Debug, Deserialize)]
pub struct RawStatic {
    #[serde(rename = "type")]
    pub type_: RawType,
    pub is_mutable: bool,
    pub expr: String,
}

/// Use/import
#[derive(Debug, Deserialize)]
pub struct RawUse {
    pub source: String,
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_optional_id")]
    pub id: Option<String>,
    pub is_glob: bool,
}

/// Macro — in rustdoc JSON v57 this is a plain string containing the macro definition
#[derive(Debug, Deserialize)]
#[serde(transparent)]
pub struct RawMacro(pub String);

/// Associated type
#[derive(Debug, Deserialize)]
pub struct RawAssocType {
    pub generics: RawGenerics,
    #[serde(default)]
    pub bounds: Vec<RawGenericBound>,
    #[serde(rename = "type")]
    pub type_: Option<RawType>,
}

/// Associated const
#[derive(Debug, Deserialize)]
pub struct RawAssocConst {
    #[serde(rename = "type")]
    pub type_: RawType,
    pub value: Option<String>,
}

/// Primitive type item (e.g. `reference`, `bool`, `i32`)
#[derive(Debug, Deserialize)]
pub struct RawPrimitive {
    pub name: String,
    #[serde(default, deserialize_with = "deserialize_id_vec")]
    pub impls: Vec<String>,
}

/// Union item (e.g. `MaybeUninit`)
#[derive(Debug, Deserialize)]
pub struct RawUnion {
    pub generics: RawGenerics,
    #[serde(default)]
    pub has_stripped_fields: bool,
    #[serde(default, deserialize_with = "deserialize_id_vec")]
    pub fields: Vec<String>,
    #[serde(default, deserialize_with = "deserialize_id_vec")]
    pub impls: Vec<String>,
}

/// Procedural macro item
#[derive(Debug, Deserialize)]
pub struct RawProcMacro {
    pub kind: String,
    #[serde(default)]
    pub helpers: Vec<String>,
}

/// Trait alias item
#[derive(Debug, Deserialize)]
pub struct RawTraitAlias {
    pub generics: RawGenerics,
    #[serde(default)]
    pub params: Vec<RawGenericBound>,
}

/// Generics definition
#[derive(Debug, Deserialize, Default)]
pub struct RawGenerics {
    #[serde(default)]
    pub params: Vec<RawGenericParam>,
    #[serde(default)]
    pub where_predicates: Vec<RawWherePredicate>,
}

#[derive(Debug, Deserialize)]
pub struct RawGenericParam {
    pub name: String,
    pub kind: RawGenericParamKind,
}

/// Generic param kind — the real rustdoc JSON uses `{"lifetime": {...}}` externally tagged
#[derive(Debug, Deserialize)]
pub enum RawGenericParamKind {
    #[serde(rename = "lifetime")]
    Lifetime { outlives: Vec<String> },
    #[serde(rename = "type")]
    Type {
        #[serde(default)]
        bounds: Vec<RawGenericBound>,
        default: Option<RawType>,
    },
    #[serde(rename = "const")]
    Const {
        #[serde(rename = "type")]
        type_: RawType,
        default: Option<String>,
    },
}

#[derive(Debug, Deserialize)]
pub enum RawWherePredicate {
    #[serde(rename = "bound_predicate")]
    Bound {
        #[serde(rename = "type")]
        type_: RawType,
        bounds: Vec<RawGenericBound>,
        #[serde(default)]
        generic_params: Vec<RawGenericParam>,
    },
    #[serde(rename = "lifetime_predicate")]
    Lifetime {
        lifetime: String,
        outlives: Vec<String>,
    },
    #[serde(rename = "eq_predicate")]
    Eq { lhs: RawType, rhs: RawType },
}

#[derive(Debug, Deserialize)]
pub enum RawGenericBound {
    #[serde(rename = "trait_bound")]
    TraitBound {
        #[serde(rename = "trait")]
        trait_: RawPath,
        #[serde(default)]
        generic_params: Vec<RawGenericParam>,
        modifier: String,
    },
    #[serde(rename = "outlives")]
    Outlives(String),
    #[serde(rename = "use")]
    Use(Vec<String>),
}

/// Path reference to a type
#[derive(Debug, Deserialize)]
pub struct RawPath {
    pub path: String,
    #[serde(deserialize_with = "deserialize_id")]
    pub id: String,
    pub args: Option<RawGenericArgs>,
}

#[derive(Debug, Deserialize)]
pub enum RawGenericArgs {
    #[serde(rename = "angle_bracketed")]
    AngleBracketed { args: Vec<RawGenericArg> },
    #[serde(rename = "parenthesized")]
    Parenthesized {
        inputs: Vec<RawType>,
        output: Option<RawType>,
    },
}

#[derive(Debug, Deserialize)]
pub enum RawGenericArg {
    #[serde(rename = "lifetime")]
    Lifetime(String),
    #[serde(rename = "type")]
    Type(RawType),
    #[serde(rename = "const")]
    Const(RawConstantValue),
    #[serde(rename = "infer")]
    Infer,
}

/// Type representation in rustdoc JSON
#[derive(Debug, Deserialize)]
pub enum RawType {
    #[serde(rename = "resolved_path")]
    ResolvedPath {
        path: String,
        #[serde(deserialize_with = "deserialize_id")]
        id: String,
        args: Option<Box<RawGenericArgs>>,
    },
    #[serde(rename = "dyn_trait")]
    DynTrait {
        traits: Vec<RawPolyTrait>,
        lifetime: Option<String>,
    },
    #[serde(rename = "generic")]
    Generic(String),
    #[serde(rename = "primitive")]
    Primitive(String),
    #[serde(rename = "function_pointer")]
    FunctionPointer(Box<RawFunctionPointer>),
    #[serde(rename = "tuple")]
    Tuple(Vec<RawType>),
    #[serde(rename = "slice")]
    Slice(Box<RawType>),
    #[serde(rename = "array")]
    Array {
        #[serde(rename = "type")]
        type_: Box<RawType>,
        len: String,
    },
    #[serde(rename = "impl_trait")]
    ImplTrait(Vec<RawGenericBound>),
    #[serde(rename = "infer")]
    Infer,
    #[serde(rename = "raw_pointer")]
    RawPointer {
        is_mutable: bool,
        #[serde(rename = "type")]
        type_: Box<RawType>,
    },
    #[serde(rename = "borrowed_ref")]
    BorrowedRef {
        lifetime: Option<String>,
        is_mutable: bool,
        #[serde(rename = "type")]
        type_: Box<RawType>,
    },
    #[serde(rename = "qualified_path")]
    QualifiedPath {
        name: String,
        args: Option<Box<RawGenericArgs>>,
        self_type: Box<RawType>,
        #[serde(rename = "trait")]
        trait_: Option<Box<RawPath>>,
    },
    #[serde(rename = "pat")]
    Pat {
        #[serde(rename = "type")]
        type_: Box<RawType>,
        __pat_unstable_do_not_use: String,
    },
}

#[derive(Debug, Deserialize)]
pub struct RawPolyTrait {
    #[serde(rename = "trait")]
    pub trait_: RawPath,
    #[serde(default)]
    pub generic_params: Vec<RawGenericParam>,
}

#[derive(Debug, Deserialize)]
pub struct RawFunctionPointer {
    pub sig: RawFunctionSignature,
    #[serde(default)]
    pub generic_params: Vec<RawGenericParam>,
    pub header: RawFunctionHeader,
}

#[derive(Debug, Deserialize)]
pub struct RawFunctionHeader {
    pub is_unsafe: bool,
    pub is_const: bool,
    pub is_async: bool,
    pub abi: RawAbi,
}

/// ABI representation — can be a simple string ("Rust") or a tagged object ({"C": {"unwind": false}})
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum RawAbi {
    Simple(String),
    Tagged(HashMap<String, serde_json::Value>),
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // ------------------------------------------------------------------------
    // ID Deserialization Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_deserialize_id_string() {
        let json = r#""abc123""#;
        let id: String = serde_json::from_str(json).unwrap();
        assert_eq!(id, "abc123");
    }

    #[test]
    fn test_deserialize_id_integer() {
        // This tests the deserialize_id function via a struct
        #[derive(Deserialize)]
        struct TestId {
            #[serde(deserialize_with = "deserialize_id")]
            id: String,
        }
        let json = r#"{"id": 12345}"#;
        let result: TestId = serde_json::from_str(json).unwrap();
        assert_eq!(result.id, "12345");
    }

    #[test]
    fn test_deserialize_id_string_value() {
        #[derive(Deserialize)]
        struct TestId {
            #[serde(deserialize_with = "deserialize_id")]
            id: String,
        }
        let json = r#"{"id": "item:42"}"#;
        let result: TestId = serde_json::from_str(json).unwrap();
        assert_eq!(result.id, "item:42");
    }

    #[test]
    fn test_deserialize_id_vec_mixed() {
        #[derive(Deserialize)]
        struct TestIds {
            #[serde(deserialize_with = "deserialize_id_vec")]
            ids: Vec<String>,
        }
        let json = r#"{"ids": [1, "two", 3, "four"]}"#;
        let result: TestIds = serde_json::from_str(json).unwrap();
        assert_eq!(result.ids, vec!["1", "two", "3", "four"]);
    }

    #[test]
    fn test_deserialize_id_vec_empty() {
        #[derive(Deserialize)]
        struct TestIds {
            #[serde(deserialize_with = "deserialize_id_vec")]
            ids: Vec<String>,
        }
        let json = r#"{"ids": []}"#;
        let result: TestIds = serde_json::from_str(json).unwrap();
        assert!(result.ids.is_empty());
    }

    #[test]
    fn test_deserialize_optional_id_null() {
        #[derive(Deserialize)]
        struct TestId {
            #[serde(deserialize_with = "deserialize_optional_id")]
            id: Option<String>,
        }
        let json = r#"{"id": null}"#;
        let result: TestId = serde_json::from_str(json).unwrap();
        assert!(result.id.is_none());
    }

    #[test]
    fn test_deserialize_optional_id_present() {
        #[derive(Deserialize)]
        struct TestId {
            #[serde(deserialize_with = "deserialize_optional_id")]
            id: Option<String>,
        }
        let json = r#"{"id": 42}"#;
        let result: TestId = serde_json::from_str(json).unwrap();
        assert_eq!(result.id, Some("42".to_string()));
    }

    #[test]
    fn test_deserialize_optional_id_vec_mixed() {
        #[derive(Deserialize)]
        struct TestIds {
            #[serde(deserialize_with = "deserialize_optional_id_vec")]
            ids: Vec<Option<String>>,
        }
        let json = r#"{"ids": [1, null, "three", null]}"#;
        let result: TestIds = serde_json::from_str(json).unwrap();
        assert_eq!(
            result.ids,
            vec![Some("1".to_string()), None, Some("three".to_string()), None]
        );
    }

    // ------------------------------------------------------------------------
    // RawItemKind Tests
    // ------------------------------------------------------------------------

    fn empty_item_kind() -> RawItemKind {
        RawItemKind {
            module: None,
            struct_: None,
            struct_field: None,
            enum_: None,
            variant: None,
            trait_: None,
            function: None,
            method: None,
            impl_: None,
            type_alias: None,
            constant: None,
            static_: None,
            use_: None,
            macro_: None,
            assoc_type: None,
            assoc_const: None,
            primitive: None,
            union_: None,
            proc_macro: None,
            trait_alias: None,
        }
    }

    fn test_function() -> RawFunction {
        RawFunction {
            sig: RawFunctionSignature {
                inputs: vec![],
                output: None,
                is_c_variadic: false,
            },
            generics: RawGenerics::default(),
            has_body: true,
            header: None,
        }
    }

    #[test]
    fn test_raw_item_kind_name_module() {
        let mut kind = empty_item_kind();
        kind.module = Some(RawModule {
            is_crate: true,
            items: vec![],
        });
        assert_eq!(kind.kind_name(), "module");
        assert!(kind.as_module().is_some());
    }

    #[test]
    fn test_raw_item_kind_name_function() {
        let mut kind = empty_item_kind();
        kind.function = Some(test_function());
        assert_eq!(kind.kind_name(), "function");
        assert!(kind.as_function().is_some());
    }

    #[test]
    fn test_raw_item_kind_as_function_prefers_function_over_method() {
        let mut kind = empty_item_kind();
        kind.function = Some(test_function());
        let mut method = test_function();
        method.has_body = false;
        kind.method = Some(method);
        assert!(kind.as_function().unwrap().has_body);
    }

    #[test]
    fn test_raw_item_kind_name_other() {
        let kind = empty_item_kind();
        assert_eq!(kind.kind_name(), "other");
    }

    // ------------------------------------------------------------------------
    // RustdocJson Parsing Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_rustdoc_json_minimal_valid() {
        let json = r#"{
            "root": "0",
            "crate_version": "0.1.0",
            "includes_private": false,
            "index": {},
            "paths": {},
            "format_version": 32
        }"#;
        let result = RustdocJson::from_str(json);
        assert!(result.is_ok());
        let doc = result.unwrap();
        assert_eq!(doc.root, "0");
        assert_eq!(doc.crate_version, Some("0.1.0".to_string()));
        assert_eq!(doc.format_version, 32);
    }

    #[test]
    fn test_rustdoc_json_root_as_integer() {
        let json = r#"{
            "root": 42,
            "crate_version": null,
            "includes_private": true,
            "index": {},
            "paths": {},
            "format_version": 35
        }"#;
        let result = RustdocJson::from_str(json);
        assert!(result.is_ok());
        let doc = result.unwrap();
        assert_eq!(doc.root, "42");
    }

    #[test]
    fn test_rustdoc_json_format_version_too_old() {
        let json = r#"{
            "root": "0",
            "crate_version": null,
            "includes_private": false,
            "index": {},
            "paths": {},
            "format_version": 20
        }"#;
        let result = RustdocJson::from_str(json);
        assert!(result.is_err());
        if let Err(RegistryError::InvalidFormat { expected, found }) = result {
            assert_eq!(found, 20);
            assert_eq!(expected, MAX_FORMAT_VERSION);
        } else {
            panic!("Expected InvalidFormat error");
        }
    }

    #[test]
    fn test_rustdoc_json_format_version_too_new() {
        let json = r#"{
            "root": "0",
            "crate_version": null,
            "includes_private": false,
            "index": {},
            "paths": {},
            "format_version": 100
        }"#;
        let result = RustdocJson::from_str(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_rustdoc_json_format_version_zero_valid() {
        // Version 0 means missing (newer format), should be valid
        let json = r#"{
            "root": "0",
            "crate_version": null,
            "includes_private": false,
            "index": {},
            "paths": {}
        }"#;
        let result = RustdocJson::from_str(json);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().format_version, 0);
    }

    #[test]
    fn test_rustdoc_json_with_external_crates() {
        let json = r#"{
            "root": "0",
            "crate_version": null,
            "includes_private": false,
            "index": {},
            "paths": {},
            "external_crates": {
                "1": {"name": "std", "html_root_url": "https://doc.rust-lang.org/stable/"},
                "2": {"name": "core", "html_root_url": null}
            },
            "format_version": 32
        }"#;
        let result = RustdocJson::from_str(json);
        assert!(result.is_ok());
        let doc = result.unwrap();
        assert_eq!(doc.external_crates.len(), 2);
        assert_eq!(doc.external_crates.get("1").unwrap().name, "std");
    }

    // ------------------------------------------------------------------------
    // RawVisibility Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_visibility_simple_public() {
        let json = r#""public""#;
        let vis: RawVisibility = serde_json::from_str(json).unwrap();
        if let RawVisibility::Simple(s) = vis {
            assert_eq!(s, "public");
        } else {
            panic!("Expected Simple visibility");
        }
    }

    #[test]
    fn test_visibility_restricted() {
        let json = r#"{"restricted": {"parent": "0", "path": "crate::foo"}}"#;
        let vis: RawVisibility = serde_json::from_str(json).unwrap();
        if let RawVisibility::Restricted { restricted } = vis {
            assert_eq!(restricted.parent, "0");
            assert_eq!(restricted.path, "crate::foo");
        } else {
            panic!("Expected Restricted visibility");
        }
    }

    // ------------------------------------------------------------------------
    // RawType Tests
    // RawType uses serde's default externally-tagged format:
    //   {"resolved_path": {"path": ..., "id": ..., "args": ...}}
    //   "infer"  (unit variant as bare string)
    // ------------------------------------------------------------------------

    #[test]
    fn test_raw_type_resolved_path() {
        let json = r#"{"resolved_path": {"path": "std::vec::Vec", "id": "0:123", "args": null}}"#;
        let ty: RawType = serde_json::from_str(json).unwrap();
        if let RawType::ResolvedPath { path, id, args } = ty {
            assert_eq!(path, "std::vec::Vec");
            assert_eq!(id, "0:123");
            assert!(args.is_none());
        } else {
            panic!("Expected ResolvedPath type");
        }
    }

    #[test]
    fn test_raw_type_infer() {
        let json = r#""infer""#;
        let ty: RawType = serde_json::from_str(json).unwrap();
        assert!(matches!(ty, RawType::Infer));
    }

    #[test]
    fn test_raw_type_raw_pointer() {
        let json = r#"{"raw_pointer": {"is_mutable": true, "type": "infer"}}"#;
        let ty: RawType = serde_json::from_str(json).unwrap();
        if let RawType::RawPointer { is_mutable, type_ } = ty {
            assert!(is_mutable);
            assert!(matches!(*type_, RawType::Infer));
        } else {
            panic!("Expected RawPointer type");
        }
    }

    #[test]
    fn test_raw_type_array() {
        let json = r#"{"array": {"type": "infer", "len": "10"}}"#;
        let ty: RawType = serde_json::from_str(json).unwrap();
        if let RawType::Array { type_, len } = ty {
            assert!(matches!(*type_, RawType::Infer));
            assert_eq!(len, "10");
        } else {
            panic!("Expected Array type");
        }
    }

    // ------------------------------------------------------------------------
    // RawStructKind Tests
    // v57 format: "unit" (bare string), {"tuple": [...]}, {"plain": {"fields": [...], ...}}
    // ------------------------------------------------------------------------

    #[test]
    fn test_raw_struct_kind_unit() {
        let json = r#""unit""#;
        let kind: RawStructKind = serde_json::from_str(json).unwrap();
        assert!(matches!(kind, RawStructKind::Unit(_)));
    }

    #[test]
    fn test_raw_struct_kind_tuple() {
        let json = r#"{"tuple": [1, null, "3"]}"#;
        let kind: RawStructKind = serde_json::from_str(json).unwrap();
        if let RawStructKind::Tuple { tuple } = kind {
            assert_eq!(tuple.len(), 3);
            assert_eq!(tuple[0], Some("1".to_string()));
            assert_eq!(tuple[1], None);
            assert_eq!(tuple[2], Some("3".to_string()));
        } else {
            panic!("Expected Tuple struct kind");
        }
    }

    #[test]
    fn test_raw_struct_kind_plain() {
        let json = r#"{"plain": {"fields": ["1", "2"], "has_stripped_fields": false}}"#;
        let kind: RawStructKind = serde_json::from_str(json).unwrap();
        if let RawStructKind::Plain { plain } = kind {
            assert_eq!(plain.fields, vec!["1", "2"]);
            assert!(!plain.has_stripped_fields);
        } else {
            panic!("Expected Plain struct kind");
        }
    }

    // ------------------------------------------------------------------------
    // RawVariant Tests
    // RawVariant is a struct with `kind: RawVariantKind` and optional `discriminant`
    // v57 format: kind is "plain" (string), {"tuple": [...]}, or {"struct": {"fields": [...]}}
    // ------------------------------------------------------------------------

    #[test]
    fn test_raw_variant_plain() {
        let json = r#"{"kind": "plain"}"#;
        let variant: RawVariant = serde_json::from_str(json).unwrap();
        assert!(matches!(variant.kind, RawVariantKind::Plain(_)));
        assert!(variant.discriminant.is_none());
    }

    #[test]
    fn test_raw_variant_plain_with_discriminant() {
        let json = r#"{"kind": "plain", "discriminant": {"expr": "42", "value": "42"}}"#;
        let variant: RawVariant = serde_json::from_str(json).unwrap();
        assert!(matches!(variant.kind, RawVariantKind::Plain(_)));
        assert_eq!(variant.discriminant.as_ref().unwrap().value, "42");
    }

    #[test]
    fn test_raw_variant_tuple() {
        let json = r#"{"kind": {"tuple": [1, null]}}"#;
        let variant: RawVariant = serde_json::from_str(json).unwrap();
        if let RawVariantKind::Tuple { tuple } = variant.kind {
            assert_eq!(tuple.len(), 2);
        } else {
            panic!("Expected Tuple variant kind");
        }
    }

    #[test]
    fn test_raw_variant_struct() {
        let json = r#"{"kind": {"struct": {"fields": ["1", "2"], "has_stripped_fields": false}}}"#;
        let variant: RawVariant = serde_json::from_str(json).unwrap();
        if let RawVariantKind::Struct { fields } = variant.kind {
            assert_eq!(fields.fields, vec!["1", "2"]);
        } else {
            panic!("Expected Struct variant kind");
        }
    }

    // ------------------------------------------------------------------------
    // RawGenericParamKind Tests
    // v57 format: externally tagged — {"lifetime": {...}}, {"type": {...}}, {"const": {...}}
    // ------------------------------------------------------------------------

    #[test]
    fn test_raw_generic_param_lifetime() {
        let json = r#"{"lifetime": {"outlives": ["'b", "'c"]}}"#;
        let param: RawGenericParamKind = serde_json::from_str(json).unwrap();
        if let RawGenericParamKind::Lifetime { outlives } = param {
            assert_eq!(outlives, vec!["'b", "'c"]);
        } else {
            panic!("Expected Lifetime param");
        }
    }

    #[test]
    fn test_raw_generic_param_type() {
        let json = r#"{"type": {"bounds": [], "default": null}}"#;
        let param: RawGenericParamKind = serde_json::from_str(json).unwrap();
        if let RawGenericParamKind::Type { bounds, default } = param {
            assert!(bounds.is_empty());
            assert!(default.is_none());
        } else {
            panic!("Expected Type param");
        }
    }

    #[test]
    fn test_raw_generic_param_const() {
        let json = r#"{"const": {"type": "infer", "default": "42"}}"#;
        let param: RawGenericParamKind = serde_json::from_str(json).unwrap();
        if let RawGenericParamKind::Const { type_, default } = param {
            assert!(matches!(type_, RawType::Infer));
            assert_eq!(default, Some("42".to_string()));
        } else {
            panic!("Expected Const param");
        }
    }

    // ------------------------------------------------------------------------
    // ItemPath Tests
    // ------------------------------------------------------------------------

    #[test]
    fn test_item_path_parsing() {
        let json = r#"{
            "crate_id": 0,
            "path": ["std", "collections", "HashMap"],
            "kind": "struct"
        }"#;
        let path: ItemPath = serde_json::from_str(json).unwrap();
        assert_eq!(path.crate_id, 0);
        assert_eq!(path.path, vec!["std", "collections", "HashMap"]);
        assert_eq!(path.kind, "struct");
    }

    // ------------------------------------------------------------------------
    // Integration Test — real core.json
    // ------------------------------------------------------------------------

    #[test]
    #[ignore] // Run with: cargo test -- --ignored test_parse_real_core_json
    fn test_parse_real_core_json() {
        use std::process::Command;
        let output = Command::new("rustup")
            .args(["run", &crate::registry::stdlib::active_toolchain(), "rustc", "--print", "sysroot"])
            .output()
            .expect("Failed to get nightly sysroot");
        if !output.status.success() {
            eprintln!("nightly toolchain not available, skipping");
            return;
        }
        let sysroot = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let json_path = std::path::Path::new(&sysroot).join("share/doc/rust/json/core.json");
        if !json_path.exists() {
            eprintln!("core.json not found at {:?}, skipping", json_path);
            return;
        }
        let result = RustdocJson::from_file(&json_path);
        match result {
            Ok(doc) => {
                assert!(
                    doc.index.len() > 40000,
                    "Expected >40K items, got {}",
                    doc.index.len()
                );
                eprintln!("Parsed core.json: {} items", doc.index.len());
            }
            Err(e) => panic!("Failed to parse core.json: {}", e),
        }
    }

    #[test]
    #[ignore]
    fn test_parse_real_std_json() {
        use std::process::Command;
        let output = Command::new("rustup")
            .args(["run", &crate::registry::stdlib::active_toolchain(), "rustc", "--print", "sysroot"])
            .output()
            .expect("Failed to get nightly sysroot");
        if !output.status.success() {
            return;
        }
        let sysroot = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let json_path = std::path::Path::new(&sysroot).join("share/doc/rust/json/std.json");
        if !json_path.exists() {
            return;
        }
        let result = RustdocJson::from_file(&json_path);
        match result {
            Ok(doc) => {
                eprintln!("Parsed std.json: {} items", doc.index.len());
            }
            Err(e) => panic!("Failed to parse std.json: {}", e),
        }
    }
}
