//! Registry type definitions for rustdoc JSON type information.
//!
//! These types are intentionally lifetime-free since they represent external
//! type information that doesn't participate in module branding.
//!
//! Note: Many fields may be unused currently but are part of the complete
//! type representation for future use.

#![allow(dead_code)]

use std::collections::HashMap;

/// Unique identifier for items (matches rustdoc format)
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct ItemId(pub String);

/// A registered item with type information
#[derive(Debug, Clone)]
pub enum RegistryItem {
    Struct(StructDef),
    Enum(EnumDef),
    Trait(TraitDef),
    Function(FunctionDef),
    TypeAlias(TypeAliasDef),
    Module(ModuleDef),
    Impl(ImplDef),
    Constant(ConstantDef),
}

/// Struct definition from rustdoc
#[derive(Debug, Clone)]
pub struct StructDef {
    pub name: String,
    pub path: Vec<String>,
    pub generics: GenericsDef,
    pub fields: Vec<FieldDef>,
    pub kind: StructKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructKind {
    Unit,
    Tuple,
    Plain,
}

#[derive(Debug, Clone)]
pub struct FieldDef {
    pub name: Option<String>,
    pub index: usize,
    pub ty: TypeRef,
}

/// Enum definition
#[derive(Debug, Clone)]
pub struct EnumDef {
    pub name: String,
    pub path: Vec<String>,
    pub generics: GenericsDef,
    pub variants: Vec<VariantDef>,
}

#[derive(Debug, Clone)]
pub struct VariantDef {
    pub name: String,
    pub kind: VariantKind,
}

#[derive(Debug, Clone)]
pub enum VariantKind {
    Unit,
    Tuple(Vec<TypeRef>),
    Struct(Vec<FieldDef>),
}

/// Trait definition
#[derive(Debug, Clone)]
pub struct TraitDef {
    pub name: String,
    pub path: Vec<String>,
    pub generics: GenericsDef,
    pub supertraits: Vec<TypeRef>,
    pub methods: Vec<MethodSig>,
    pub associated_types: Vec<AssociatedTypeDef>,
}

#[derive(Debug, Clone)]
pub struct MethodSig {
    pub name: String,
    pub generics: GenericsDef,
    pub inputs: Vec<(String, TypeRef)>,
    pub output: TypeRef,
    pub has_self: bool,
    pub self_kind: SelfKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelfKind {
    Value,
    Ref,
    RefMut,
    None,
}

/// Type alias definition
#[derive(Debug, Clone)]
pub struct TypeAliasDef {
    pub name: String,
    pub path: Vec<String>,
    pub generics: GenericsDef,
    pub target: TypeRef,
}

/// Function definition
#[derive(Debug, Clone)]
pub struct FunctionDef {
    pub name: String,
    pub path: Vec<String>,
    pub sig: MethodSig,
}

/// Impl block definition
#[derive(Debug, Clone)]
pub struct ImplDef {
    pub generics: GenericsDef,
    pub self_ty: TypeRef,
    pub trait_: Option<TypeRef>,
    pub methods: Vec<MethodSig>,
    pub associated_types: Vec<(String, TypeRef)>,
}

/// Module definition
#[derive(Debug, Clone)]
pub struct ModuleDef {
    pub name: String,
    pub path: Vec<String>,
    pub items: Vec<ItemId>,
}

/// Constant definition
#[derive(Debug, Clone)]
pub struct ConstantDef {
    pub name: String,
    pub path: Vec<String>,
    pub ty: TypeRef,
    pub value: Option<String>,
}

/// Associated type definition
#[derive(Debug, Clone)]
pub struct AssociatedTypeDef {
    pub name: String,
    pub bounds: Vec<TypeRef>,
    pub default: Option<TypeRef>,
}

/// Impl info for trait implementations lookup
#[derive(Debug, Clone)]
pub struct ImplInfo {
    pub trait_name: String,
    pub associated_types: HashMap<String, TypeRef>,
    pub generic_bindings: HashMap<String, TypeRef>,
}

/// Reference to a type (lifetime-free)
#[derive(Debug, Clone, PartialEq)]
pub enum TypeRef {
    /// Primitive types
    Primitive(PrimitiveTypeRef),

    /// Named type with optional generic args
    Named { path: Vec<String>, args: Vec<TypeRef> },

    /// Generic parameter (e.g., T)
    Generic(String),

    /// Reference type
    Ref {
        mutable: bool,
        lifetime: Option<String>,
        inner: Box<TypeRef>,
    },

    /// Raw pointer
    RawPointer { mutable: bool, inner: Box<TypeRef> },

    /// Tuple
    Tuple(Vec<TypeRef>),

    /// Slice [T]
    Slice(Box<TypeRef>),

    /// Array [T; N]
    Array { inner: Box<TypeRef>, len: usize },

    /// Function pointer fn(A, B) -> C
    FnPointer {
        inputs: Vec<TypeRef>,
        output: Box<TypeRef>,
    },

    /// Associated type <T as Trait>::Type or T::Type
    QualifiedPath {
        self_ty: Box<TypeRef>,
        trait_: Option<Box<TypeRef>>,
        name: String,
    },

    /// impl Trait
    ImplTrait(Vec<TypeRef>),

    /// dyn Trait
    DynTrait(Vec<TypeRef>),

    /// Never type !
    Never,

    /// Unit ()
    Unit,

    /// Inferred type _
    Infer,

    /// Unresolved/unknown
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimitiveTypeRef {
    Bool,
    Char,
    Str,
    U8,
    U16,
    U32,
    U64,
    U128,
    Usize,
    I8,
    I16,
    I32,
    I64,
    I128,
    Isize,
    F32,
    F64,
}

/// Generics definition
#[derive(Debug, Clone, Default)]
pub struct GenericsDef {
    pub params: Vec<GenericParamDef>,
    pub where_clauses: Vec<WherePredicate>,
}

#[derive(Debug, Clone)]
pub struct GenericParamDef {
    pub name: String,
    pub kind: GenericParamKind,
}

#[derive(Debug, Clone)]
pub enum GenericParamKind {
    Type { bounds: Vec<TypeRef> },
    Lifetime,
    Const { ty: TypeRef },
}

#[derive(Debug, Clone)]
pub struct WherePredicate {
    pub ty: TypeRef,
    pub bounds: Vec<TypeRef>,
}
