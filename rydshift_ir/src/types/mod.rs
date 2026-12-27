//! Resolved types.
//!
//! Parameters retain their declaration identity. An associated-type projection owns its complete
//! trait reference and associated-item identity, so a back end never normalizes it or guesses an
//! associated type from the receiver's concrete shape.

use super::call::{ConstArgument, TraitId};
use super::generics::{GenericArgument, GenericParamId, TraitRef};
use super::host::HostType;
use super::std_item::{StdTrait, StdType};
use super::symbol::SymbolId;

pub mod clone_from;
pub mod constants;
pub mod flags;
pub mod folded;
mod interned;
mod made;
pub mod operated;
mod pointees;
mod queries;
mod rekeyed;
mod replace;
pub mod tried;

pub use flags::TypeFlags;
pub use interned::{Ty, Tys};
pub use rekeyed::Unmapped;

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IntType {
    I8,
    I16,
    I32,
    I64,
    I128,
    Isize,
    U8,
    U16,
    U32,
    U64,
    U128,
    Usize,
}

impl IntType {
    /// Whether the type holds negative values.
    pub const fn is_signed(self) -> bool {
        match self {
            Self::I8 | Self::I16 | Self::I32 | Self::I64 | Self::I128 | Self::Isize => true,
            Self::U8 | Self::U16 | Self::U32 | Self::U64 | Self::U128 | Self::Usize => false,
        }
    }

    /// The type of the same width that holds negative values where this one does not, and the
    /// other way round: what `cast_signed` and `cast_unsigned` give.
    pub const fn of_other_sign(self) -> Self {
        match self {
            Self::I8 => Self::U8,
            Self::I16 => Self::U16,
            Self::I32 => Self::U32,
            Self::I64 => Self::U64,
            Self::I128 => Self::U128,
            Self::Isize => Self::Usize,
            Self::U8 => Self::I8,
            Self::U16 => Self::I16,
            Self::U32 => Self::I32,
            Self::U64 => Self::I64,
            Self::U128 => Self::I128,
            Self::Usize => Self::Isize,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FloatType {
    F32,
    F64,
}

impl FloatType {
    /// The type as Rust writes it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::F32 => "f32",
            Self::F64 => "f64",
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum ArrayLength {
    Constant(u64),
    Parameter(GenericParamId),
    /// A length computed of const parameters and constants where the code is generic, as
    /// `N + 1` or `T::SIZE` under `generic_const_exprs`.
    Computed(ComputedLength),
}

/// An array length that is a const expression: the operation over its operands rustc retained,
/// a `usize`, which its key identifies.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct ComputedLength {
    pub expression: Box<crate::expression::Expression>,
    pub key: crate::call::ConstKey,
}

impl PartialEq for ComputedLength {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for ComputedLength {}

impl std::hash::Hash for ComputedLength {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.key.hash(state);
    }
}

/// The type of a value. Lifetimes are checked by rustc and are not part of it. Its parts are
/// interned (`Ty`, `Tys`): a type is a node of its own over the trees every place shares.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Type {
    Unit,
    Never,
    Bool,
    Char,
    /// The unsized `str`; it appears behind a reference.
    Str,
    Int(IntType),
    Float(FloatType),
    Parameter(GenericParamId),
    Projection {
        trait_ref: Box<TraitRef>,
        associated: AssociatedTypeId,
    },
    Reference {
        mutable: bool,
        pointee: Ty,
    },
    /// `*const T` or `*mut T`: what a reference to the pointee is, or no value at all.
    RawPointer {
        mutable: bool,
        pointee: Ty,
    },
    Tuple(Tys),
    Array {
        element: Ty,
        length: ArrayLength,
    },
    Slice(Ty),
    Function {
        params: Tys,
        output: Ty,
        captures: Captures,
        cloning: Cloning,
        /// Whether a call hands it the caller's location: a `#[track_caller]` closure. A
        /// function pointer and a `dyn Fn` are never handed one.
        caller: CallerTracking,
    },
    /// A dynamically dispatched value.
    TraitObject(Box<TraitObject>),
    /// An algebraic data type declared by this crate, with its type arguments, then each of its
    /// projections (`Adt::projections`) at them, as the code that names it normalizes it, and
    /// its const arguments.
    Adt(SymbolId, Tys, Box<Vec<ConstArgument>>),
    /// A type of the standard library, with its type arguments.
    Std(StdType, Tys),
    /// A type a platform provides: boxed, since few types are one and what it says of the
    /// platform's is larger than any other type.
    Host(Box<HostType>),
}

/// Whether a call of a closure, or a resumption of an async body, hands it its caller's location:
/// a `#[track_caller]` one.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CallerTracking {
    Own,
    Tracked,
}

impl CallerTracking {
    pub fn tracks(self) -> bool {
        match self {
            Self::Own => false,
            Self::Tracked => true,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum AssociatedTypeId {
    User(SymbolId),
    Std(StdAssociatedType),
}

/// `dyn Trait<Argument, Associated = Type>`: the principal trait of a trait object's vtable, the
/// arguments of that trait, after `Self`, and the associated types the trait object fixes.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct TraitObject {
    pub trait_id: TraitId,
    pub arguments: Vec<GenericArgument>,
    pub associated: Vec<ObjectBinding>,
}

/// An associated type a trait object fixes, of its trait or of a supertrait: two supertraits may
/// each declare one of the same name, as `Index` and `Future` each have an `Output`.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct ObjectBinding {
    /// The trait that declares it, at its arguments after `Self`.
    pub trait_id: TraitId,
    pub arguments: Vec<GenericArgument>,
    pub associated: AssociatedTypeId,
    pub ty: Type,
}

impl TraitObject {
    /// The arguments that are types, in order.
    pub fn types(&self) -> impl Iterator<Item = &Type> {
        self.arguments.iter().filter_map(GenericArgument::as_type)
    }

    /// The trait reference of a value of `self_ty` the object holds.
    pub fn trait_ref(&self, self_ty: Type) -> TraitRef {
        TraitRef {
            trait_id: self.trait_id,
            self_ty,
            arguments: self.arguments.clone(),
        }
    }

    /// What an object of an iterator trait yields: its `Item`. `None` for an object of any
    /// other trait.
    pub fn iterator_item(&self) -> Option<&Type> {
        if !matches!(
            self.trait_id,
            TraitId::Std(
                StdTrait::Iterator | StdTrait::DoubleEndedIterator | StdTrait::ExactSizeIterator
            )
        ) {
            return None;
        }
        self.fixed_by(
            TraitId::Std(StdTrait::Iterator),
            &AssociatedTypeId::Std(StdAssociatedType::Item),
        )
    }

    /// What the object fixes `associated` of `trait_ref` at, the object being its `Self`.
    pub fn fixed(&self, trait_ref: &TraitRef, associated: &AssociatedTypeId) -> Option<&Type> {
        fixed_among(&self.associated, trait_ref, associated)
    }

    /// What the object fixes `associated` at, by its name alone: of an object whose traits
    /// declare no two associated types of one name, as a standard trait's and its supertraits'.
    pub fn fixed_named(&self, associated: &AssociatedTypeId) -> Option<&Type> {
        self.associated
            .iter()
            .find(|binding| binding.associated == *associated)
            .map(|binding| &binding.ty)
    }

    /// What the object fixes `associated` of `trait_id`, at its one instance, at.
    pub fn fixed_by(&self, trait_id: TraitId, associated: &AssociatedTypeId) -> Option<&Type> {
        self.associated
            .iter()
            .find(|binding| binding.trait_id == trait_id && binding.associated == *associated)
            .map(|binding| &binding.ty)
    }

    /// The types the object fixes its associated types at.
    pub fn fixed_types(&self) -> impl Iterator<Item = &Type> {
        self.associated.iter().map(|binding| &binding.ty)
    }
}

/// What `bindings`, an object's, fix `associated` of `trait_ref` at, the object being its `Self`.
pub fn fixed_among<'binding>(
    bindings: &'binding [ObjectBinding],
    trait_ref: &TraitRef,
    associated: &AssociatedTypeId,
) -> Option<&'binding Type> {
    let declared = |binding: &&ObjectBinding| {
        binding.trait_id == trait_ref.trait_id && binding.associated == *associated
    };
    let mut candidates = bindings.iter().filter(declared);
    let first = candidates.next()?;
    // Only one trait declared at two instances takes its arguments to tell them apart.
    match candidates.next() {
        None => Some(&first.ty),
        Some(_) => bindings
            .iter()
            .filter(declared)
            .find(|binding| binding.arguments == trait_ref.arguments)
            .map(|binding| &binding.ty),
    }
}

impl ObjectBinding {
    /// The types it names: its trait's arguments, and what it fixes.
    pub fn types(&self) -> impl Iterator<Item = &Type> {
        self.arguments
            .iter()
            .filter_map(GenericArgument::as_type)
            .chain(std::iter::once(&self.ty))
    }
}

/// How a clone of a callable value is made.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Cloning {
    /// It holds nothing a clone copies: a function, a closure that borrows, or one that holds
    /// only `Copy` values it never changes. A clone is the value.
    Shares,
    /// A closure that holds values a clone copies: a clone is made again from clones of them.
    Remakes,
}

/// What a callable value owns, and so drops when it is dropped.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Captures {
    /// A function item, or a closure that owns nothing with a destructor.
    None,
    /// A function pointer: it owns nothing, and is equal to another by the function's address,
    /// which a back end keeps with it wherever generic code holds it.
    Pointer,
    /// A closure that owns the values it captured by move: their types.
    Owned(Tys),
    /// `dyn Fn…`: what it owns is known only to the closure behind it.
    Unknown,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum StdAssociatedType {
    /// What conforms to the protocol of Swift's a trait stands for, of a type that implements the
    /// trait: no associated type of Rust's.
    Content,
    Err,
    Error,
    /// `BuildHasher::Hasher`: the hasher a state makes.
    Hasher,
    IntoIter,
    Item,
    Output,
    Residual,
    /// `Residual::TryType`.
    TryType,
    Owned,
    Target,
}

impl StdAssociatedType {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "Err" => Some(Self::Err),
            "Error" => Some(Self::Error),
            "Hasher" => Some(Self::Hasher),
            "IntoIter" => Some(Self::IntoIter),
            "Item" => Some(Self::Item),
            "Output" => Some(Self::Output),
            "Residual" => Some(Self::Residual),
            "TryType" => Some(Self::TryType),
            "Owned" => Some(Self::Owned),
            "Target" => Some(Self::Target),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Content => "Content",
            Self::Err => "Err",
            Self::Error => "Error",
            Self::Hasher => "Hasher",
            Self::IntoIter => "IntoIter",
            Self::Item => "Item",
            Self::Output => "Output",
            Self::Residual => "Residual",
            Self::TryType => "TryType",
            Self::Owned => "Owned",
            Self::Target => "Target",
        }
    }
}
