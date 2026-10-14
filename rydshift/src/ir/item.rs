//! Items and the declarations owned by traits and impls.

use std::borrow::Cow;

use super::adt::Adt;
use super::body::Body;
use super::call::Proof;
use super::generics::{Generics, TraitRef};
use super::island::Island;
use super::symbol::{LocalId, SpanId, SymbolId};
use super::types::{AssociatedTypeId, Type};

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub enum Item {
    Adt(Adt),
    TypeAlias(TypeAlias),
    Constant(Constant),
    Function(Function),
    Trait(Trait),
    Impl(Impl),
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct TypeAlias {
    pub symbol: SymbolId,
    pub generics: Generics,
    pub ty: Type,
    pub reachable: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Constant {
    pub symbol: SymbolId,
    pub ty: Type,
    pub value: Box<super::expression::Expression>,
    pub kind: ConstantKind,
    pub reachable: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConstantKind {
    Const(ConstantRead),
    Static { mutable: bool },
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConstantRead {
    Shared,
    Copied,
    Fresh,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Function {
    pub symbol: SymbolId,
    pub generics: Generics,
    pub output: Type,
    pub code: Code,
    /// Whether code outside this crate can call the function.
    pub reachable: bool,
}

/// What a function is made of: a body to translate, or an export of an island to reach.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub enum Code {
    /// The parameters bind locals of the body.
    Body {
        params: Vec<Param>,
        body: Box<Body>,
    },
    Island(Island),
}

impl Function {
    /// The declared type of each parameter, in order: what whoever uses the function from
    /// outside needs of its parameters, and all it needs.
    pub fn parameter_types(&self) -> Vec<Cow<'_, Type>> {
        match &self.code {
            Code::Body { params, .. } => params
                .iter()
                .map(|param| Cow::Borrowed(&param.ty))
                .collect(),
            Code::Island(island) => island
                .params
                .iter()
                .map(|param| Cow::Borrowed(&param.ty))
                .collect(),
        }
    }

    /// The declared type of the parameter at `index`.
    pub fn parameter_type(&self, index: usize) -> Option<Cow<'_, Type>> {
        self.parameter_types().into_iter().nth(index)
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Trait {
    pub symbol: SymbolId,
    pub generics: Generics,
    pub supertraits: Vec<TraitRef>,
    pub methods: Vec<TraitMethod>,
    pub associated_types: Vec<AssociatedTypeDeclaration>,
    pub associated_constants: Vec<AssociatedConstantDeclaration>,
    pub reachable: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct TraitMethod {
    pub symbol: SymbolId,
    pub generics: Generics,
    pub params: Vec<Type>,
    pub output: Type,
    pub default: Option<Function>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct AssociatedTypeDeclaration {
    pub id: AssociatedTypeId,
    pub bounds: Vec<TraitRef>,
    pub default: Option<Type>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct AssociatedConstantDeclaration {
    pub symbol: SymbolId,
    pub ty: Type,
    pub default: Option<Constant>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Impl {
    pub symbol: SymbolId,
    pub trait_ref: Option<TraitRef>,
    pub self_ty: Type,
    pub generics: Generics,
    pub functions: Vec<Function>,
    pub associated_types: Vec<AssociatedTypeValue>,
    pub associated_constants: Vec<Constant>,
    /// Parts of `Self` that a `Copy` impl copies through a bound. Empty for every other impl.
    pub copy_parts: Vec<Proof>,
    /// The bounds the trait declares on its other parameters, proved for this impl, in the
    /// order the trait lists its bounds. A default method is called with them. A bound on
    /// `Self` has none: the impl and its supertraits' are that proof.
    pub trait_bounds: Vec<Option<Proof>>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct AssociatedTypeValue {
    pub id: AssociatedTypeId,
    pub ty: Type,
    pub proofs: Vec<Proof>,
}

impl Item {
    pub fn function(&self, symbol: SymbolId) -> Option<&Function> {
        match self {
            Item::Function(function) if function.symbol == symbol => Some(function),
            Item::Impl(implementation) => implementation
                .functions
                .iter()
                .find(|function| function.symbol == symbol),
            Item::Trait(trait_item) => trait_item.methods.iter().find_map(|method| {
                method
                    .default
                    .as_ref()
                    .filter(|function| function.symbol == symbol)
            }),
            Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) | Item::Function(_) => None,
        }
    }
}

/// A parameter: the local it binds and its type.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Param {
    pub local: LocalId,
    pub ty: Type,
    pub span: SpanId,
    /// An irrefutable pattern destructured from the temporary parameter binding.
    pub pattern: Option<super::pattern::Pattern>,
}
