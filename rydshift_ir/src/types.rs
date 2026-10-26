//! Resolved types.
//!
//! Parameters retain their declaration identity. An associated-type projection owns its complete
//! trait reference and associated-item identity, so a back end never normalizes it or guesses an
//! associated type from the receiver's concrete shape.

use super::call::TraitId;
use super::generics::{GenericParamId, TraitRef};
use super::std_item::{StdTrait, StdType};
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

impl IntType {
    /// Whether the type holds negative values.
    pub const fn is_signed(self) -> bool {
        match self {
            Self::I8 | Self::I16 | Self::I32 | Self::I64 | Self::I128 | Self::Isize => true,
            Self::U8 | Self::U16 | Self::U32 | Self::U64 | Self::U128 | Self::Usize => false,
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
    /// A type the host platform provides: a struct a crate declares with
    /// `#[rydshift::host(..)]`, whose values are the platform's own. Nothing of the crate
    /// drops one.
    Host(HostType),
}

/// What a host type is on the platform.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum HostType {
    /// An object of an interface, by the platform's name for it: `Element`.
    Interface(String),
    /// Any value of the platform.
    Value,
    /// A function of the platform, which a callback is.
    Function,
    /// A class of the runtime's that stands for the platform, over Rust types: the future of a
    /// promise over what it settles to, a worker over the messages it is sent and sends.
    Runtime {
        class: HostClass,
        arguments: Vec<Type>,
    },
}

/// A class of the runtime's that a host type is.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HostClass {
    /// The platform's promise, as a future that settles to its argument.
    Promise,
    /// A worker the program spawned, sent its first argument and sending its second.
    Worker,
    /// A worker's own side: sent its first argument, sending its second.
    WorkerScope,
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

impl TraitObject {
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
        self.associated
            .iter()
            .find(|(id, _)| *id == AssociatedTypeId::Std(StdAssociatedType::Item))
            .map(|(_, item)| item)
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
    /// `BuildHasher::Hasher`: the hasher a state makes.
    Hasher,
    IntoIter,
    Item,
    Output,
    Owned,
    Target,
}

impl Type {
    /// The type parameters the type mentions, in the order it mentions them, after `found`.
    pub fn collect_parameters(&self, found: &mut Vec<GenericParamId>) {
        match self {
            Type::Parameter(parameter) => {
                if !found.contains(parameter) {
                    found.push(parameter.clone());
                }
            }
            Type::Reference { pointee, .. } => pointee.collect_parameters(found),
            Type::Slice(element) | Type::Array { element, .. } => element.collect_parameters(found),
            Type::Tuple(parts) | Type::Adt(_, parts) | Type::Std(_, parts) => {
                for part in parts {
                    part.collect_parameters(found);
                }
            }
            Type::Function {
                params,
                output,
                captures,
                ..
            } => {
                for param in params {
                    param.collect_parameters(found);
                }
                output.collect_parameters(found);
                if let Captures::Owned(owned) = captures {
                    for owned in owned {
                        owned.collect_parameters(found);
                    }
                }
            }
            Type::TraitObject(object) => {
                for (_, associated) in &object.associated {
                    associated.collect_parameters(found);
                }
            }
            Type::Projection { trait_ref, .. } => {
                trait_ref.self_ty.collect_parameters(found);
                for argument in &trait_ref.arguments {
                    argument.collect_parameters(found);
                }
            }
            Type::Host(HostType::Runtime { arguments, .. }) => {
                for argument in arguments {
                    argument.collect_parameters(found);
                }
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Host(_) => {}
        }
    }

    /// The type of the items of a standard iterator that says what it yields.
    /// Whether `self` is one type whatever generic code it is in: no type parameter or associated
    /// type names part of it, and no closure, each of which is a type of its own.
    pub fn is_one_type(&self) -> bool {
        match self {
            Type::Parameter(_) | Type::Projection { .. } | Type::Function { .. } => false,
            Type::Reference { pointee, .. } | Type::Slice(pointee) => pointee.is_one_type(),
            Type::Array { element, .. } => element.is_one_type(),
            Type::Tuple(parts) | Type::Adt(_, parts) | Type::Std(_, parts) => {
                parts.iter().all(Type::is_one_type)
            }
            Type::TraitObject(object) => object.associated.iter().all(|(_, ty)| ty.is_one_type()),
            Type::Host(HostType::Runtime { arguments, .. }) => {
                arguments.iter().all(Type::is_one_type)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Host(_) => true,
        }
    }

    pub fn iterator_item(&self) -> Option<&Type> {
        match self.peel_references() {
            Type::Std(
                StdType::Iterator | StdType::Iterated(_) | StdType::Peekable | StdType::VecSplice,
                arguments,
            ) => arguments.first(),
            // An iterator trait object, behind a box or not, yields what it names.
            Type::Std(StdType::Box, arguments) => arguments.first()?.iterator_item(),
            Type::TraitObject(object) => object.iterator_item(),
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
            | StdType::DefaultHasher
            | StdType::RandomState
            | StdType::BuildHasherDefault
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
            | StdType::TypeId
            | StdType::Discriminant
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
            | StdType::RangeView
            | StdType::Poll
            | StdType::Bound
            | StdType::Cow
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
            | StdType::HashEntry(_)
            | StdType::BTreeEntry(_)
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
            Type::Host(HostType::Runtime { arguments, .. }) => {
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

impl StdAssociatedType {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "Err" => Some(Self::Err),
            "Error" => Some(Self::Error),
            "Hasher" => Some(Self::Hasher),
            "IntoIter" => Some(Self::IntoIter),
            "Item" => Some(Self::Item),
            "Output" => Some(Self::Output),
            "Owned" => Some(Self::Owned),
            "Target" => Some(Self::Target),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Err => "Err",
            Self::Error => "Error",
            Self::Hasher => "Hasher",
            Self::IntoIter => "IntoIter",
            Self::Item => "Item",
            Self::Output => "Output",
            Self::Owned => "Owned",
            Self::Target => "Target",
        }
    }
}
