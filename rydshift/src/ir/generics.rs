//! Generic parameters and declared trait bounds.

use super::call::TraitId;
use super::types::Type;

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct GenericParamId {
    pub index: u32,
    pub name: String,
    pub is_self: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct GenericParam {
    pub id: GenericParamId,
    pub kind: GenericParamKind,
    /// Whether a value of the parameter may have drop glue: false for a const parameter, and
    /// for a type the bounds of its item make `Copy`.
    pub may_need_drop: bool,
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
