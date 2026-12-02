//! Resolved call targets, generic arguments, and the proof of each declared bound.

use self::supertraits::SupertraitStep;
use super::generics::TraitRef;
use super::layout::LayoutSite;
use super::std_item::StdTrait;
use super::std_item::fmt::FmtTrait;
use super::std_item::fmt::Written;
use super::std_item::hasher::HasherMethod;
use super::std_item::io::{BufReadMethod, IoReadMethod, IoWriteMethod, SeekMethod};
use super::std_item::item::StdItem;
use super::std_item::traits::ViewTrait;
use super::symbol::{CallerLocation, SymbolId};
use super::types::{AssociatedTypeId, Type};

mod std_method_paths;
pub mod supertraits;

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Call {
    pub item: CallItem,
    pub type_arguments: Vec<Type>,
    /// The self type whose trait impl a direct trait-method call selected. Other calls have none.
    pub selected_self_ty: Option<Type>,
    pub const_arguments: Vec<ConstArgument>,
    /// The proof of each of the callee's bounds that bears one. A call of a method of a trait of
    /// the crate's on a trait object then holds the proof of each function-trait bound the trait
    /// declares on one of its parameters, at the call's types.
    pub proofs: Vec<Proof>,
    /// The layouts the callee is handed: what a standard sort sorts, or what a function of a
    /// crate needs.
    pub layouts: Option<LayoutSite>,
    /// The caller location handed to a `#[track_caller]` callee.
    pub caller: Option<CallerLocation>,
    /// The location this call would hand a callee that tracks its caller, whether or not the one
    /// it reaches does: none for a call the IR makes itself or a function named as a value.
    pub site: Option<CallerLocation>,
    /// A call through a bound of a provided method of an iterator trait: what an impl of the
    /// program's that writes its own of the method is handed, where the bound's impl is one.
    pub provided: Option<Box<ProvidedCall>>,
}

impl Call {
    /// A call of `item` of the standard library that takes nothing but its arguments: no type
    /// arguments, proofs, layouts or caller location.
    pub fn std(item: crate::std_item::item::StdItem) -> Call {
        Call {
            item: CallItem::Std(item),
            type_arguments: Vec::new(),
            selected_self_ty: None,
            const_arguments: Vec::new(),
            proofs: Vec::new(),
            layouts: None,
            caller: None,
            site: None,
            provided: None,
        }
    }
}

/// What a call through a bound of a provided method of an iterator trait hands an impl's own of
/// the method, as the trait declares it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct ProvidedCall {
    pub method: crate::provided::ProvidedMethod,
    /// The proof of the trait the method is of, of the receiver's type: the record of the
    /// receiver's impl, which carries the impl's own of the method where it writes one.
    pub receiver: Proof,
    /// The type, const and proof arguments of the method's own generics, the proofs in the order
    /// the trait declares its bounds.
    pub arguments: MethodArguments,
    /// The generics the trait declares the method with, its own after the trait's `Self`.
    pub declared: crate::generics::Generics,
    /// The types of the parameters the trait declares the method with, `self` first, and of what
    /// it gives, in the terms of `declared`.
    pub params: Vec<crate::types::Type>,
    pub output: crate::types::Type,
    /// The generics each provided method the method's default reaches is declared with, in
    /// whatever order: an impl's own of one is called where it writes none of this one.
    pub links: Vec<ProvidedLink>,
}

/// A provided method a default reaches, as its trait declares it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct ProvidedLink {
    pub method: crate::provided::ProvidedMethod,
    pub declared: crate::generics::Generics,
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
    /// `Extend::extend_one` and `extend_reserve`, of any impl: the impl's own, or Rust's default
    /// over its `extend` and one that reserves nothing.
    ExtendOne,
    ExtendReserve,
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
    /// `Termination::report`.
    Report,
    /// `BuildHasher::build_hasher`: a hasher made by the impl.
    BuildHasher,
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
    /// Of a trait of the crate's, the proof at this proof's types of each bound the trait declares
    /// on one of its type parameters or associated types: what a back end that holds such a type
    /// otherwise than the impl writes the witness of the bound at its own form from.
    pub members: Vec<Proof>,
    /// Of a trait of the crate's, each trait object of the crate's traits a method of the trait
    /// takes or gives at this proof's types, or a method of one of those does in turn, with the
    /// proofs of the bounds of their methods' own: what a back end that meets the trait by
    /// forwarding each method to the impl crosses those objects by.
    pub objects: Vec<crate::body::ObjectProofs>,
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
    /// Where the impl is the standard library's `From` of a value for a box of an object that may
    /// be sent to another thread: what a worker's message copies the object it makes by.
    pub object_copy: Option<Box<super::coercion::ObjectCopy>>,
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
    /// The proof with each type it names, and each its nested proofs name, as `replace` makes it.
    pub fn map_types(&self, replace: &impl Fn(&Type) -> Type) -> Self {
        let source = match &self.source {
            ProofSource::AssociatedTypeBound {
                source,
                associated,
                bound_index,
                supertraits,
                own,
                layouts,
            } => ProofSource::AssociatedTypeBound {
                source: Box::new(source.map_types(replace)),
                associated: associated.clone(),
                bound_index: *bound_index,
                supertraits: supertraits.clone(),
                own: own
                    .iter()
                    .map(|proof| proof.as_ref().map(|proof| proof.map_types(replace)))
                    .collect(),
                layouts: *layouts,
            },
            other @ (ProofSource::Local(_)
            | ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::Platform
            | ProofSource::EnclosingBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::HandedTypeIdentity(_)
            | ProofSource::OpaqueZip) => other.clone(),
        };
        Self {
            trait_ref: self.trait_ref.map_types(replace),
            declared_trait_ref: self
                .declared_trait_ref
                .as_ref()
                .map(|declared| Box::new(declared.map_types(replace))),
            source,
            type_arguments: self.type_arguments.iter().map(replace).collect(),
            nested: self
                .nested
                .iter()
                .map(|proof| proof.map_types(replace))
                .collect(),
            supertraits: self
                .supertraits
                .iter()
                .map(|proof| proof.map_types(replace))
                .collect(),
            ..self.clone()
        }
    }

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
            members: Vec::new(),
            objects: Vec::new(),
            overflow: None,
            layouts: None,
            eq: EqCapability::No,
            trusted: TrustedCapability::No,
            object_copy: None,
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
            TraitRef::of_types(TraitId::Std(StdTrait::Extend), extended, vec![item]),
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
    /// The platform's own conformance of one of its types to a protocol of Swift's, or its
    /// builder's of a tuple, `()` or an optional, whose parts' proofs are nested.
    Platform,
    EnclosingBound {
        index: usize,
        supertraits: Vec<SupertraitStep>,
    },
    AssociatedTypeBound {
        source: Box<Proof>,
        associated: AssociatedTypeId,
        bound_index: usize,
        supertraits: Vec<SupertraitStep>,
        /// The proof of each bound the associated type declares of its own parameters
        /// (`AssociatedTypeDeclaration::own_bounds`), at the arguments the projection gives them,
        /// none for a marker: what the record's member of a type generic over parameters of its
        /// own is handed.
        own: Vec<Option<Proof>>,
        /// What the use hands the record's member of a type generic over parameters of its own
        /// of the layouts and the codecs the impl's proofs of the type's bounds need of them, the
        /// type's requirements (`Layouts::requirements`, `Layouts::codecs`).
        layouts: Option<super::layout::LayoutSite>,
    },
    Vtable {
        supertraits: Vec<SupertraitStep>,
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
/// build hands the runtime, and their layouts on the target, which the payload's object keeps.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct PayloadIdentities {
    pub static_str: TypeIdentity,
    pub string: TypeIdentity,
    pub static_str_layout: super::layout::TypeLayout,
    pub string_layout: super::layout::TypeLayout,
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
