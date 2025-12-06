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
    pub attrs: Vec<String>,
    /// Item-specific data
    pub inner: RawItemKind,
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
    pub parent: String,
    pub path: String,
}

/// Item kind with inner data
/// New rustdoc format uses {"function": {...}} instead of {"kind": "function", "inner": {...}}
#[derive(Debug, Deserialize)]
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
}

impl RawItemKind {
    /// Get the item kind as a string
    pub fn kind_name(&self) -> &'static str {
        if self.module.is_some() { "module" }
        else if self.struct_.is_some() { "struct" }
        else if self.struct_field.is_some() { "struct_field" }
        else if self.enum_.is_some() { "enum" }
        else if self.variant.is_some() { "variant" }
        else if self.trait_.is_some() { "trait" }
        else if self.function.is_some() { "function" }
        else if self.method.is_some() { "method" }
        else if self.impl_.is_some() { "impl" }
        else if self.type_alias.is_some() { "type_alias" }
        else if self.constant.is_some() { "constant" }
        else if self.static_.is_some() { "static" }
        else if self.use_.is_some() { "use" }
        else if self.macro_.is_some() { "macro" }
        else if self.assoc_type.is_some() { "assoc_type" }
        else if self.assoc_const.is_some() { "assoc_const" }
        else { "other" }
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

#[derive(Debug, Deserialize)]
#[serde(tag = "kind")]
pub enum RawStructKind {
    #[serde(rename = "unit")]
    Unit,
    #[serde(rename = "tuple")]
    Tuple {
        #[serde(deserialize_with = "deserialize_optional_id_vec")]
        fields: Vec<Option<String>>,
    },
    #[serde(rename = "plain")]
    Plain {
        #[serde(deserialize_with = "deserialize_id_vec")]
        fields: Vec<String>,
    },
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

/// Enum variant
#[derive(Debug, Deserialize)]
#[serde(tag = "kind")]
pub enum RawVariant {
    #[serde(rename = "plain")]
    Plain,
    #[serde(rename = "tuple")]
    Tuple {
        #[serde(deserialize_with = "deserialize_optional_id_vec")]
        fields: Vec<Option<String>>,
    },
    #[serde(rename = "struct")]
    Struct {
        #[serde(deserialize_with = "deserialize_id_vec")]
        fields: Vec<String>,
    },
}

/// Trait item
#[derive(Debug, Deserialize)]
pub struct RawTrait {
    pub is_auto: bool,
    pub is_unsafe: bool,
    #[serde(default)]
    pub is_object_safe: bool,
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
    pub negative: bool,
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

/// Macro
#[derive(Debug, Deserialize)]
pub struct RawMacro {
    pub macro_: String,
}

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

#[derive(Debug, Deserialize)]
#[serde(tag = "kind")]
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
#[serde(tag = "kind")]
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
#[serde(tag = "kind")]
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
    pub id: String,
    pub args: Option<RawGenericArgs>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind")]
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
#[serde(tag = "kind")]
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
#[serde(tag = "kind")]
pub enum RawType {
    #[serde(rename = "resolved_path")]
    ResolvedPath {
        path: String,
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
        args: Box<RawGenericArgs>,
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
    pub abi: String,
}
