//! Generic parameters and declared trait bounds.

use super::call::{ConstArgument, TraitId};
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
    /// A constant a type holds that reads a const parameter, which the type's drop glue is handed.
    GlueConstant,
    /// An associated type a trait object leaves open, which code written for any object of the
    /// trait is generic at.
    ObjectMember,
    /// A parameter of an associated type's own, at its place among them, which code written for
    /// any arguments of the type is generic at.
    AssociatedOwn,
    /// A `Cow` whose borrow generic code keeps the place of, which no type says of itself, at its
    /// place among those a back end names.
    KeptCow,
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
    /// Whether it may stand for an unsized type, as one bounded `?Sized` and a trait's `Self` may.
    /// False for a const parameter.
    pub may_be_unsized: bool,
}

impl GenericParam {
    /// The argument that names the parameter itself: the type or the constant it stands for.
    pub fn argument(&self) -> GenericArgument {
        match self.kind {
            GenericParamKind::Type => GenericArgument::Type(Type::Parameter(self.id.clone())),
            GenericParamKind::Const(_) => {
                GenericArgument::Const(ConstArgument::Parameter(self.id.clone()))
            }
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum GenericParamKind {
    Type,
    Const(Type),
}

/// An argument a trait or an associated type is named at, in the order the item declares its
/// parameters: `Packs<4>` and `Packs<8>` are two traits, `Self::Buffer<4>` and `Self::Buffer<8>`
/// two types.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum GenericArgument {
    Type(Type),
    Const(ConstArgument),
}

impl GenericArgument {
    pub fn as_type(&self) -> Option<&Type> {
        match self {
            Self::Type(ty) => Some(ty),
            Self::Const(_) => None,
        }
    }

    /// The argument with its type, where it is one, as `replace` makes it.
    pub fn map_type(&self, replace: impl FnOnce(&Type) -> Type) -> Self {
        match self {
            Self::Type(ty) => Self::Type(replace(ty)),
            Self::Const(constant) => Self::Const(constant.clone()),
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct TraitRef {
    pub trait_id: TraitId,
    pub self_ty: Type,
    /// The trait's arguments after `Self`, and, of a projection's, the associated type's own
    /// after them.
    pub arguments: Vec<GenericArgument>,
}

impl TraitRef {
    /// A trait reference whose arguments are all types, as every standard trait's are.
    pub fn of_types(trait_id: TraitId, self_ty: Type, arguments: Vec<Type>) -> Self {
        Self {
            trait_id,
            self_ty,
            arguments: arguments.into_iter().map(GenericArgument::Type).collect(),
        }
    }

    /// The arguments that are types, in order.
    pub fn types(&self) -> impl Iterator<Item = &Type> {
        self.arguments.iter().filter_map(GenericArgument::as_type)
    }

    /// The arguments that are constants, in order: what an impl of the trait gives a default
    /// method of it before the method's own.
    pub fn constants(&self) -> impl Iterator<Item = &ConstArgument> {
        self.arguments.iter().filter_map(|argument| match argument {
            GenericArgument::Const(constant) => Some(constant),
            GenericArgument::Type(_) => None,
        })
    }

    /// Whether it names a type parameter anywhere, in its type or its arguments, as a projection
    /// does, or a const parameter among its arguments: generic code is then handed what proves
    /// it, which only its caller can choose.
    pub fn mentions_parameters(&self) -> bool {
        if self.self_ty.mentions_parameters() {
            return true;
        }
        self.arguments.iter().any(|argument| match argument {
            GenericArgument::Type(ty) => ty.mentions_parameters(),
            GenericArgument::Const(constant) => constant.mentions_parameters(),
        })
    }

    pub fn map_types(&self, replace: impl Fn(&Type) -> Type) -> Self {
        Self {
            trait_id: self.trait_id,
            self_ty: replace(&self.self_ty),
            arguments: self
                .arguments
                .iter()
                .map(|argument| argument.map_type(&replace))
                .collect(),
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Default, Debug)]
pub struct Generics {
    pub params: Vec<GenericParam>,
    pub bounds: Vec<TraitRef>,
    pub projections: Vec<ProjectionEquality>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct ProjectionEquality {
    pub projection: Type,
    pub value: Type,
}
