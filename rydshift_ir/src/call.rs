//! Resolved call targets, generic arguments, and the proof of each declared bound.

use super::generics::TraitRef;
use super::layout::LayoutSite;
use super::std_item::fmt::FmtTrait;
use super::std_item::fmt::Written;
use super::std_item::hasher::HasherMethod;
use super::std_item::io::{BufReadMethod, IoReadMethod, IoWriteMethod, SeekMethod};
use super::std_item::traits::ViewTrait;
use super::std_item::{StdItem, StdTrait};
use super::symbol::{CallerLocation, SymbolId};
use super::types::{AssociatedTypeId, Type};

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Call {
    pub item: CallItem,
    pub type_arguments: Vec<Type>,
    /// The self type whose trait impl a direct trait-method call selected. Other calls have none.
    pub selected_self_ty: Option<Type>,
    pub const_arguments: Vec<ConstArgument>,
    pub proofs: Vec<Proof>,
    /// The layouts the callee is handed: what a standard sort sorts, or what a function of a
    /// crate needs.
    pub layouts: Option<LayoutSite>,
    /// The caller location handed to a `#[track_caller]` callee.
    pub caller: Option<CallerLocation>,
    /// The location this call would hand a callee that tracks its caller, whether or not the one
    /// it reaches does: none for a call the IR makes itself or a function named as a value.
    pub site: Option<CallerLocation>,
}

/// What a trait method used as a value is handed for the generics it declares itself.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default)]
pub struct MethodArguments {
    /// The type arguments of the trait, then of the method.
    pub type_arguments: Vec<Type>,
    /// The method's own const arguments: the record holds the trait's.
    pub const_arguments: Vec<ConstArgument>,
    /// The proof of each bound the method declares.
    pub proofs: Vec<Proof>,
    /// What the method's own type parameters build that the impl meeting it may sort by
    /// (`Layouts::requirements`).
    pub layouts: Option<crate::layout::LayoutSite>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum CallItem {
    Function(SymbolId),
    TraitMethod {
        trait_id: TraitId,
        method: TraitMethodId,
    },
    Std(StdItem),
    /// An operation on the platform.
    Host(Box<super::host::HostCall>),
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum TraitMethodId {
    User(SymbolId),
    Std(StdTraitMethod),
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StdTraitMethod {
    pub trait_id: StdTrait,
    pub method: StdTraitMethodName,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum StdTraitMethodName {
    From,
    Into,
    Deref,
    DerefMut,
    IndexMut,
    TryFrom,
    TryInto,
    IntoIterator,
    FromIterator,
    Index,
    Hash,
    /// `FromStr::from_str`, which parses as `str::parse` does.
    FromStr,
    Format(FmtTrait),
    /// `as_ref`, `borrow` and their mutable kin.
    View(ViewTrait),
    ToString,
    ToOwned,
    /// `Iterator::sum` and `product` into a type, and `Extend::extend` of one, where a bound
    /// or an impl of the crate's makes them: the resolver makes these calls itself.
    Sum,
    Product,
    Extend,
    /// `Any::type_id`.
    TypeId,
    /// `Error::source`.
    Source,
    /// A method of `Hasher`.
    Hasher(HasherMethod),
    /// A method of `fmt::Write`.
    Write(Written),
    /// A method of `io::Write`.
    IoWrite(IoWriteMethod),
    /// A method of `io::Read`, `io::BufRead` or `io::Seek`.
    IoRead(IoReadMethod),
    BufRead(BufReadMethod),
    Seek(SeekMethod),
    /// `RangeBounds::start_bound`, `end_bound` or `contains`.
    RangeBounds(RangeBoundsMethod),
}

/// A method of `RangeBounds`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RangeBoundsMethod {
    StartBound,
    EndBound,
    /// `contains`, which the trait gives as comparing the item with each end.
    Contains,
}

impl RangeBoundsMethod {
    /// The method of `RangeBounds` named `name`.
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "start_bound" => Some(Self::StartBound),
            "end_bound" => Some(Self::EndBound),
            "contains" => Some(Self::Contains),
            _ => None,
        }
    }
}

impl StdTraitMethod {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::convert::From::from" => Self {
                trait_id: StdTrait::From,
                method: StdTraitMethodName::From,
            },
            "core::convert::Into::into" => Self {
                trait_id: StdTrait::Into,
                method: StdTraitMethodName::Into,
            },
            "core::convert::TryFrom::try_from" => Self {
                trait_id: StdTrait::TryFrom,
                method: StdTraitMethodName::TryFrom,
            },
            "core::convert::TryInto::try_into" => Self {
                trait_id: StdTrait::TryInto,
                method: StdTraitMethodName::TryInto,
            },
            "core::ops::deref::Deref::deref" => Self {
                trait_id: StdTrait::Deref,
                method: StdTraitMethodName::Deref,
            },
            "core::ops::deref::DerefMut::deref_mut" => Self {
                trait_id: StdTrait::DerefMut,
                method: StdTraitMethodName::DerefMut,
            },
            "core::iter::traits::collect::IntoIterator::into_iter" => Self {
                trait_id: StdTrait::IntoIterator,
                method: StdTraitMethodName::IntoIterator,
            },
            "core::iter::traits::collect::FromIterator::from_iter"
            | "core::iter::traits::iterator::Iterator::collect" => Self {
                trait_id: StdTrait::FromIterator,
                method: StdTraitMethodName::FromIterator,
            },
            "core::ops::index::Index::index" => Self {
                trait_id: StdTrait::Index,
                method: StdTraitMethodName::Index,
            },
            "core::ops::index::IndexMut::index_mut" => Self {
                trait_id: StdTrait::IndexMut,
                method: StdTraitMethodName::IndexMut,
            },
            "core::str::traits::FromStr::from_str" => Self {
                trait_id: StdTrait::FromStr,
                method: StdTraitMethodName::FromStr,
            },
            "core::hash::Hash::hash" => Self {
                trait_id: StdTrait::Hash,
                method: StdTraitMethodName::Hash,
            },
            "core::fmt::Display::fmt" => Self {
                trait_id: StdTrait::Fmt(FmtTrait::Display),
                method: StdTraitMethodName::Format(FmtTrait::Display),
            },
            "core::error::Error::source" => Self {
                trait_id: StdTrait::Error,
                method: StdTraitMethodName::Source,
            },
            "core::any::Any::type_id" => Self {
                trait_id: StdTrait::Any,
                method: StdTraitMethodName::TypeId,
            },
            "alloc::string::ToString::to_string" => Self {
                trait_id: StdTrait::ToString,
                method: StdTraitMethodName::ToString,
            },
            "alloc::borrow::ToOwned::to_owned" => Self {
                trait_id: StdTrait::ToOwned,
                method: StdTraitMethodName::ToOwned,
            },
            "core::fmt::Debug::fmt" => Self {
                trait_id: StdTrait::Fmt(FmtTrait::Debug),
                method: StdTraitMethodName::Format(FmtTrait::Debug),
            },
            "core::fmt::Write::write_fmt" => Self {
                trait_id: StdTrait::FmtWrite,
                method: StdTraitMethodName::Write(Written::Arguments),
            },
            "core::fmt::Write::write_str" => Self {
                trait_id: StdTrait::FmtWrite,
                method: StdTraitMethodName::Write(Written::Text),
            },
            "core::fmt::Write::write_char" => Self {
                trait_id: StdTrait::FmtWrite,
                method: StdTraitMethodName::Write(Written::Char),
            },
            _ if let Some(method) = path
                .strip_prefix("core::ops::range::RangeBounds::")
                .and_then(RangeBoundsMethod::parse) =>
            {
                Self {
                    trait_id: StdTrait::RangeBounds,
                    method: StdTraitMethodName::RangeBounds(method),
                }
            }
            _ if let Some(method) = IoWriteMethod::parse(path) => Self {
                trait_id: StdTrait::IoWrite,
                method: StdTraitMethodName::IoWrite(method),
            },
            _ if let Some(method) = HasherMethod::of_path(path) => Self {
                trait_id: StdTrait::Hasher,
                method: StdTraitMethodName::Hasher(method),
            },
            _ => {
                let view = ViewTrait::of_method(path)?;
                Self {
                    trait_id: StdTrait::View(view),
                    method: StdTraitMethodName::View(view),
                }
            }
        })
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Proof {
    pub trait_ref: TraitRef,
    /// The same bound before a callee's type arguments are substituted, where this proof is
    /// handed to that callee. A back end uses its parameter forms to preserve representations
    /// fixed by the callee's generic signature.
    pub declared_trait_ref: Option<Box<TraitRef>>,
    pub source: ProofSource,
    pub type_arguments: Vec<Type>,
    pub const_arguments: Vec<ConstArgument>,
    pub nested: Box<[Proof]>,
    pub supertraits: Vec<Proof>,
    /// The overflow behavior of the item that selected this proof. Standard operator witnesses
    /// use it because two items of one module may make different choices.
    pub overflow: Option<super::operator::Overflow>,
    /// What the record of a local impl is handed for the layouts its methods need.
    pub layouts: Option<LayoutSite>,
    /// Whether this `PartialEq` implementation also satisfies `Eq`. Generic evidence carries the
    /// decision from its caller because standard implementations can specialize on it.
    pub eq: EqCapability,
    /// Whether this `Debug` type is an iterator Rust may read by position without changing it.
    pub trusted: TrustedCapability,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum EqCapability {
    No,
    Yes,
    Handed,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TrustedCapability {
    No,
    Yes,
    Handed,
}

impl Proof {
    /// A proof by the standard library's own impl of `trait_ref`, standing on `nested`.
    pub fn standard(trait_ref: TraitRef, nested: Vec<Proof>) -> Self {
        Self {
            trait_ref,
            declared_trait_ref: None,
            source: ProofSource::Standard,
            type_arguments: Vec::new(),
            const_arguments: Vec::new(),
            nested: nested.into_boxed_slice(),
            supertraits: Vec::new(),
            overflow: None,
            layouts: None,
            eq: EqCapability::No,
            trusted: TrustedCapability::No,
        }
    }

    /// The standard library's `Extend` of `extended` by `item`: a tuple's extends each of its
    /// collections by the matching part of each item, as Rust's impl for tuples does.
    pub fn standard_extend(extended: Type, item: Type) -> Self {
        let nested = match (&extended, &item) {
            (Type::Tuple(fields), Type::Tuple(items)) => fields
                .iter()
                .zip(items)
                .map(|(field, item)| Self::standard_extend(field.clone(), item.clone()))
                .collect(),
            _ => Vec::new(),
        };
        Self::standard(
            TraitRef {
                trait_id: TraitId::Std(StdTrait::Extend),
                self_ty: extended,
                arguments: vec![item],
            },
            nested,
        )
    }

    /// The `Clone` a conversion of the standard library's this proves clones what it borrows by:
    /// a bound of the `From` impl it selects, of the `From` an `Into` holds, or of the `ToOwned`
    /// by which a `Cow` owns what it borrows.
    pub fn conversion_clone(&self) -> Option<&Proof> {
        self.nested.iter().find_map(|nested| {
            if nested.trait_ref.trait_id == TraitId::Std(StdTrait::Clone) {
                Some(nested)
            } else if [StdTrait::From, StdTrait::ToOwned]
                .into_iter()
                .any(|trait_id| nested.trait_ref.trait_id == TraitId::Std(trait_id))
            {
                nested.conversion_clone()
            } else {
                None
            }
        })
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum ProofSource {
    Local(SymbolId),
    Standard,
    Builtin,
    EnclosingBound {
        index: usize,
        supertraits: Vec<TraitId>,
    },
    AssociatedTypeBound {
        source: Box<Proof>,
        associated: AssociatedTypeId,
        bound_index: usize,
        supertraits: Vec<TraitId>,
    },
    Vtable {
        supertraits: Vec<TraitId>,
    },
    /// The standard library's `Debug` of `PhantomData`, which writes `PhantomData<` and the name
    /// of the type it marks: that name, as rustc writes it.
    TypeName(String),
    /// The same in generic code, where the name is that of the layout the site hands on.
    HandedTypeName(super::layout::LayoutSite),
    /// The standard library's `Any` of a type the program names: the type's identity.
    TypeIdentity(TypeIdentity),
    /// The same in generic code, of a type built of its parameters: the identity is that of the
    /// whole type the site hands on, whose callers know it.
    HandedTypeIdentity(super::layout::LayoutSite),
    /// The standard library's `Debug` of a `Zip` of two `TrustedRandomAccessNoCoerce` iterators,
    /// which writes `Zip` alone.
    OpaqueZip,
}

/// What rustc's `TypeId` of a type holds: a hash of the type, the same in every crate and every
/// build, which tells each type of the program apart.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug,
)]
pub struct TypeIdentity(pub u128);

impl std::fmt::Display for TypeIdentity {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{:032x}", self.0)
    }
}

impl TypeIdentity {
    /// The word `TypeId` holds first on a little-endian target: the hash's low half.
    pub fn low(self) -> u64 {
        u64::try_from(self.0 & u128::from(u64::MAX)).unwrap_or(u64::MAX)
    }

    /// The word it holds second: the hash's high half.
    pub fn high(self) -> u64 {
        u64::try_from(self.0 >> 64).unwrap_or(u64::MAX)
    }
}

/// The identities of the types the runtime makes a panic's payload of, which the program's
/// build hands the runtime.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct PayloadIdentities {
    pub static_str: TypeIdentity,
    pub string: TypeIdentity,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum ConstArgument {
    Parameter(super::generics::GenericParamId),
    /// A value, of the parameter's type.
    Value {
        value: super::expression::Literal,
        ty: Type,
    },
    /// A value built of parts: a struct or an enum of the crate, a tuple or an array, of such
    /// values and of scalars.
    Built {
        expression: Box<super::expression::Expression>,
        /// rustc's canonical spelling, which identifies this structural constant.
        key: String,
    },
}

impl ConstArgument {
    /// Whether `constants` are each a parameter, no two the same: the arguments of a type that
    /// stands for it at every value of its own const parameters.
    pub fn distinct_parameters(constants: &[ConstArgument]) -> bool {
        constants.iter().enumerate().all(|(position, constant)| {
            matches!(constant, ConstArgument::Parameter(id)
            if !constants.iter().take(position).any(|earlier| {
                matches!(earlier, ConstArgument::Parameter(other) if other == id)
            }))
        })
    }
}

impl PartialEq for ConstArgument {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Parameter(left), Self::Parameter(right)) => left == right,
            (
                Self::Value {
                    value: left_value,
                    ty: left_ty,
                },
                Self::Value {
                    value: right_value,
                    ty: right_ty,
                },
            ) => left_value == right_value && left_ty == right_ty,
            (Self::Built { key: left, .. }, Self::Built { key: right, .. }) => left == right,
            (Self::Parameter(_) | Self::Value { .. } | Self::Built { .. }, _) => false,
        }
    }
}

impl Eq for ConstArgument {}

impl std::hash::Hash for ConstArgument {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::mem::discriminant(self).hash(state);
        match self {
            Self::Parameter(parameter) => parameter.hash(state),
            Self::Value { value, ty } => {
                value.hash(state);
                ty.hash(state);
            }
            Self::Built { key, .. } => key.hash(state),
        }
    }
}

/// A trait.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TraitId {
    Std(StdTrait),
    User(SymbolId),
}
