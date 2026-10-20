//! Resolved types.
//!
//! Parameters retain their declaration identity. An associated-type projection owns its complete
//! trait reference and associated-item identity, so a back end never normalizes it or guesses an
//! associated type from the receiver's concrete shape.

use super::call::TraitId;
use super::generics::{GenericParamId, TraitRef};
use super::std_item::StdType;
use super::symbol::SymbolId;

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

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FloatType {
    F32,
    F64,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum ArrayLength {
    Constant(u64),
    Parameter(GenericParamId),
}

/// The type of a value. Lifetimes are checked by rustc and are not part of it.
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
        pointee: Box<Type>,
    },
    Tuple(Vec<Type>),
    Array {
        element: Box<Type>,
        length: ArrayLength,
    },
    Slice(Box<Type>),
    Function {
        params: Vec<Type>,
        output: Box<Type>,
        captures: Captures,
        cloning: Cloning,
    },
    /// A dynamically dispatched value.
    TraitObject(TraitObject),
    /// An algebraic data type declared by this crate, with its type arguments.
    Adt(SymbolId, Vec<Type>),
    /// A type of the standard library, with its type arguments.
    Std(StdType, Vec<Type>),
    /// A type the host platform provides, by the name the platform gives it: a DOM `Element`.
    /// It is opaque here, and a back end either has it or rejects it.
    Host(String),
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum AssociatedTypeId {
    User(SymbolId),
    Std(StdAssociatedType),
}

/// `dyn Trait<Associated = Type>`: the principal trait of a trait object's vtable, and the
/// associated types the trait object fixes.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct TraitObject {
    pub trait_id: TraitId,
    pub associated: Vec<(AssociatedTypeId, Type)>,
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
    /// A function, or a closure that owns nothing with a destructor.
    None,
    /// A closure that owns the values it captured by move: their types.
    Owned(Vec<Type>),
    /// `dyn Fn…`: what it owns is known only to the closure behind it.
    Unknown,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum StdAssociatedType {
    Err,
    Error,
    IntoIter,
    Item,
    Output,
    Target,
}

impl StdAssociatedType {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "Err" => Some(Self::Err),
            "Error" => Some(Self::Error),
            "IntoIter" => Some(Self::IntoIter),
            "Item" => Some(Self::Item),
            "Output" => Some(Self::Output),
            "Target" => Some(Self::Target),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Err => "Err",
            Self::Error => "Error",
            Self::IntoIter => "IntoIter",
            Self::Item => "Item",
            Self::Output => "Output",
            Self::Target => "Target",
        }
    }
}

impl Type {
    /// The type of the items of a standard iterator that says what it yields.
    pub fn iterator_item(&self) -> Option<&Type> {
        match self.peel_references() {
            Type::Std(
                StdType::Iterator | StdType::Iterated(_) | StdType::Peekable | StdType::VecSplice,
                arguments,
            ) => arguments.first(),
            _ => None,
        }
    }

    /// What an iterator or a future of the standard library owns, which is dropped with it:
    /// the types after what it yields and what names it.
    pub fn owned_by_iterator(std_type: StdType, arguments: &[Type]) -> &[Type] {
        let named = match std_type {
            StdType::Iterated(iterator) => iterator.named_types().count(),
            StdType::Option
            | StdType::Result
            | StdType::String
            | StdType::Vec
            | StdType::SliceIter
            | StdType::SliceIterMut
            | StdType::OptionIter
            | StdType::RangeInclusive
            | StdType::Range
            | StdType::RangeFrom
            | StdType::Box
            | StdType::Rc
            | StdType::Weak
            | StdType::Mutex
            | StdType::MutexGuard
            | StdType::RwLock
            | StdType::RwLockReadGuard
            | StdType::RwLockWriteGuard
            | StdType::PoisonError
            | StdType::TryLockError
            | StdType::Instant
            | StdType::SystemTime
            | StdType::SystemTimeError
            | StdType::Cell
            | StdType::RefCell
            | StdType::Ref
            | StdType::RefMut
            | StdType::MaybeUninit
            | StdType::ManuallyDrop
            | StdType::ExitCode
            | StdType::FmtArguments
            | StdType::FmtArgument
            | StdType::ParseIntError
            | StdType::Utf8Error
            | StdType::FromUtf8Error
            | StdType::TryFromIntError
            | StdType::CharTryFromError
            | StdType::Duration
            | StdType::ParseFloatError
            | StdType::ParseBoolError
            | StdType::ParseCharError
            | StdType::Ordering
            | StdType::Alignment
            | StdType::AssertKind
            | StdType::Chars
            | StdType::CharToLowercase
            | StdType::CharToUppercase
            | StdType::RangeFull
            | StdType::PhantomData
            | StdType::Future
            | StdType::Context
            | StdType::Waker
            | StdType::Poll
            | StdType::Pin
            | StdType::VecSplice
            | StdType::Windows
            | StdType::Chunks
            | StdType::CharIndices
            | StdType::Bytes
            | StdType::StrSplit
            | StdType::SplitWhitespace
            | StdType::Lines
            | StdType::FmtError
            | StdType::Formatter
            | StdType::DebugStruct
            | StdType::DebugTuple
            | StdType::DebugList
            | StdType::DebugSet
            | StdType::DebugMap
            | StdType::HashMap
            | StdType::HashSet
            | StdType::BTreeMap
            | StdType::BTreeSet
            | StdType::VecDeque
            | StdType::BinaryHeap
            | StdType::Reverse
            | StdType::HashMapIntoIter
            | StdType::HashMapIter
            | StdType::MapValues
            | StdType::MapKeys
            | StdType::BTreeMapRange
            | StdType::HashEntry
            | StdType::BTreeEntry
            | StdType::RangeTo
            | StdType::RangeToInclusive
            | StdType::Peekable
            | StdType::Iterator => 0,
        };
        arguments.get(named.saturating_add(1)..).unwrap_or_default()
    }

    /// The type behind any references.
    pub fn peel_references(&self) -> &Type {
        match self {
            Type::Reference { pointee, .. } => pointee.peel_references(),
            other => other,
        }
    }

    pub fn contains_trait_object(&self) -> bool {
        match self {
            Type::TraitObject(_) => true,
            Type::Projection { trait_ref, .. } => {
                trait_ref.self_ty.contains_trait_object()
                    || trait_ref.arguments.iter().any(Type::contains_trait_object)
            }
            Type::Reference { pointee, .. } | Type::Slice(pointee) => {
                pointee.contains_trait_object()
            }
            Type::Tuple(fields) => fields.iter().any(Type::contains_trait_object),
            Type::Array { element, .. } => element.contains_trait_object(),
            Type::Function { params, output, .. } => {
                params.iter().any(Type::contains_trait_object) || output.contains_trait_object()
            }
            Type::Adt(_, arguments) | Type::Std(_, arguments) => {
                arguments.iter().any(Type::contains_trait_object)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Host(_) => false,
        }
    }
}
