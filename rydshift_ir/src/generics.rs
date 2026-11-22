//! Generic parameters and declared trait bounds.

use super::call::TraitId;
use super::link::ItemKey;
use super::symbol::SymbolId;
use super::types::Type;

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct GenericParamId {
    pub index: u32,
    pub name: String,
    pub is_self: bool,
    /// The item that declares it: two items' parameters are never one, whatever their index and
    /// name, wherever the IR holds them side by side.
    pub owner: ParamOwner,
}

/// The item that declares a generic parameter.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ParamOwner {
    /// An item of the crate, or of a crate it links.
    Item(SymbolId),
    /// An item no symbol of the build names, as the standard library's, by rustc's hash of its
    /// path.
    Library(ItemKey),
    /// A stand-in a back end makes for what its code is generic at that no item declares.
    Placeholder(Placeholder),
}

/// What a back end's own stand-in for a generic parameter stands for.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Placeholder {
    /// A projection a type holds, which the type's drop glue is written generic at.
    GlueProjection,
    /// An associated type a trait object leaves open, which code written for any object of the
    /// trait is generic at.
    ObjectMember,
    /// A parameter of an associated type's own, at its place among them, which code written for
    /// any arguments of the type is generic at.
    AssociatedOwn,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct GenericParam {
    pub id: GenericParamId,
    pub kind: GenericParamKind,
    /// Whether a value of the parameter may have drop glue: false for a const parameter, and
    /// for a type the bounds of its item make `Copy`.
    pub may_need_drop: bool,
    /// Whether its item may observe a value of the parameter as itself rather than only call
    /// it: always for a parameter of a type, a trait or an impl, and for a function's where it
    /// may give one back to its caller or bounds it by a trait beside the function traits and
    /// the markers. False for a const parameter.
    pub value_observed: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum GenericParamKind {
    Type,
    Const(Type),
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct TraitRef {
    pub trait_id: TraitId,
    pub self_ty: Type,
    pub arguments: Vec<Type>,
}

impl TraitRef {
    /// Whether it names a type parameter anywhere, in its type or its arguments, as a projection
    /// does: generic code is then handed what proves it, which only its caller can choose.
    pub fn mentions_parameters(&self) -> bool {
        let mut mentioned = Vec::new();
        self.self_ty.collect_parameters(&mut mentioned);
        for argument in &self.arguments {
            argument.collect_parameters(&mut mentioned);
        }
        !mentioned.is_empty()
    }

    pub fn map_types(&self, replace: impl Fn(&Type) -> Type) -> Self {
        Self {
            trait_id: self.trait_id,
            self_ty: replace(&self.self_ty),
            arguments: self.arguments.iter().map(&replace).collect(),
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Default, Debug)]
pub struct Generics {
    pub params: Vec<GenericParam>,
    pub bounds: Vec<TraitRef>,
    pub projections: Vec<ProjectionEquality>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct ProjectionEquality {
    pub projection: Type,
    pub value: Type,
}
