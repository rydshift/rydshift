//! Resolved call targets, generic arguments, and the proof of each declared bound.

use self::supertraits::SupertraitStep;
use super::generics::TraitRef;
use super::layout::LayoutSite;
use super::std_item::StdTrait;
use super::std_item::item::StdItem;
use super::symbol::{CallerLocation, SymbolId};
use super::types::{AssociatedTypeId, Type};

mod const_key;
pub mod proofs;
mod std_method_paths;
pub mod std_methods;
pub mod supertraits;

pub use const_key::{ComputedKey, ConstKey};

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

    /// The proofs a value the call hands may be called through: the call's own, then those of
    /// the provided method it stands for, which an impl's own of the method is handed.
    pub fn callable_proofs(&self) -> impl Iterator<Item = &Proof> + Clone {
        self.proofs.iter().chain(
            self.provided
                .iter()
                .flat_map(|provided| &provided.arguments.proofs),
        )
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
    /// What the call hands the method, as the method takes it, which an impl's own of it or of a
    /// method its default reaches is handed: the call's own arguments are what the standard
    /// library's function takes, an iterator made of what it iterates.
    pub operands: Vec<crate::expression::Expression>,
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
    Std(std_methods::StdTraitMethod),
}

/// The proof of a bound. One proof stands in many places: a bound met again inside the proofs of
/// other bounds is the same proof, so a clone shares it, and serialization within
/// `shared::sharing` writes it once (`crate::shared`).
#[derive(Clone, Debug)]
pub struct Proof(std::sync::Arc<ProofNode>);

/// What a proof holds.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct ProofNode {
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
    /// Of the standard library's impl of `Index`, `Deref`, `AsRef`, `Borrow` or a mutable one of
    /// them for a collection, how the elements lie that it lends: what the impl's record places
    /// them by, where the crate makes addresses.
    pub elements: Option<Box<super::body::LaidElements>>,
    /// Whether this `PartialEq` implementation also satisfies `Eq`. Generic evidence carries the
    /// decision from its caller because standard implementations can specialize on it.
    pub eq: EqCapability,
    /// Of a `PartialEq` impl that is also `Eq`, the proof of the program's impl of `Eq` where it
    /// writes its own `assert_receiver_is_total_eq`, which a call through a bound reaches.
    pub asserted: Option<Box<Proof>>,
    /// Whether this `Debug` type is an iterator Rust may read by position without changing it.
    pub trusted: TrustedCapability,
    /// Where the impl is the standard library's `From` of a value for a box of an object that may
    /// be sent to another thread: what a worker's message copies the object it makes by.
    pub object_copy: Option<Box<super::coercion::ObjectCopy>>,
    /// Whether the record is the proof's own or that of the proof it is made inside of.
    pub recurrence: Recurrence,
}

/// Whose record a proof is.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Recurrence {
    /// Its own, made of what it carries.
    Own,
    /// That of the nearest proof it is made inside of at the same trait and types, which a
    /// supertrait's record reaches again: `impl<T: Sub> Super for T` where `trait Sub: Super` is
    /// one. It carries what that proof's impl is chosen by, but no supertraits, which are its own.
    Enclosing,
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
        /// What the projection gives each constant of the type's own, in order, which the record's
        /// member is handed first.
        constants: Vec<ConstArgument>,
        /// What the use hands the record's member of a type generic over parameters of its own
        /// of the layouts and the codecs the impl's proofs of the type's bounds need of them, the
        /// type's requirements (`Layouts::requirements`, `Layouts::codecs`).
        layouts: Option<super::layout::LayoutSite>,
    },
    Vtable {
        supertraits: Vec<SupertraitStep>,
        /// Where in `nested` the proofs start of the bounds the object's own trait and each
        /// supertrait of the crate's it reaches declare of other than `Self`, at the types the
        /// object gives each: what the object's witness of each is handed for the trait's own.
        reached: usize,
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
        /// What identifies this constant.
        key: ConstKey,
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
