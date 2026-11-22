//! Generic parameters and declared trait bounds.

use super::call::TraitId;
use super::types::Type;

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct GenericParamId {
    pub index: u32,
    pub name: String,
    pub is_self: bool,
    /// The item that declares it, where that is not the item whose types name it: a parameter
    /// of another item's declaration, resolved beside the code that calls it, is never one of
    /// that code's own, whatever its index and name.
    #[serde(default)]
    pub owner: Option<ParamOwner>,
}

/// The item that declares a generic parameter named in the types of another.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ParamOwner {
    /// A provided method of an iterator trait, whose declaration a call through a bound hands
    /// an impl's own of it as (`ProvidedCall`).
    Provided(crate::provided::ProvidedMethod),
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
