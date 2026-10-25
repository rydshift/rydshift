//! Items of the standard library, as enums. `resolve` parses a definition path into one of
//! these once; nothing after it sees the path.

/// An enum of standard items, each parsed from the names Rust gives it.
macro_rules! parsed_items {
    ($(#[$attribute:meta])* $visibility:vis enum $name:ident { $($variant:ident = $rust:literal $(| $alias:literal)*,)* }) => {
        $(#[$attribute])*
        #[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
        $visibility enum $name {
            $($variant,)*
        }

        impl $name {
            pub fn parse(name: &str) -> Option<Self> {
                Some(match name {
                    $($rust $(| $alias)* => Self::$variant,)*
                    _ => return None,
                })
            }
        }
    };
}

/// An enum of methods that keeps the name Rust gives each: parsed into a variant once and
/// printed from it, with no string compared in between.
macro_rules! named_methods {
    ($(#[$attribute:meta])* $visibility:vis enum $name:ident { $($variant:ident = $rust:literal,)* }) => {
        parsed_items! {
            $(#[$attribute])*
            $visibility enum $name {
                $($variant = $rust,)*
            }
        }

        impl $name {
            /// The method's name in Rust.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $rust,)*
                }
            }
        }
    };
}

pub mod any;
pub mod cell;
pub mod char;
pub mod clone;
pub mod cmp;
pub mod collection;
pub mod collection_method;
pub mod constant;
pub mod duration;
pub mod fmt;
pub mod future;
pub mod hasher;
pub mod hint;
pub mod iter;
pub mod iterator_type;
pub mod library;
pub mod mem;
pub mod num;
pub mod ops;
pub mod option_result;
pub mod ownership;
pub mod panic;
pub mod range;
pub mod slice;
pub mod special;
pub mod string;
pub mod traits;
pub mod vec;

use super::operator::{BinaryOp, UnaryOp};
use any::AnyFunction;
use cell::CellFunction;
use char::CharFunction;
use clone::CloneFunction;
use cmp::CmpFunction;
use collection::CollectionFunction;
use collection_method::CollectionCall;
use duration::DurationFunction;
use fmt::{FmtFunction, FmtTrait};
use future::FutureFunction;
use hint::HintFunction;
use iter::IterFunction;
use library::LibraryFunction;
use mem::MemFunction;
use num::NumFunction;
use ops::OpsFunction;
use option_result::OptionResultFunction;
use panic::PanicFunction;
use range::RangeFunction;
use slice::SliceFunction;
use string::StringFunction;
use traits::ViewTrait;
use vec::VecFunction;

/// Which of a map's entry types a value is of: `Entry`, or the entry one of its variants holds.
/// The three are one value in the runtime, which an entry's pattern binds as it is.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum EntryVariant {
    Entry,
    Occupied,
    Vacant,
}

/// A type of the standard library.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum StdType {
    Option,
    Result,
    String,
    Vec,
    SliceIter,
    SliceIterMut,
    OptionIter,
    RangeInclusive,
    Range,
    RangeFrom,
    Box,
    /// `Rc` and `Arc`: the runtime has one thread, so they are the same pointer.
    Rc,
    /// `rc::Weak` and `sync::Weak`, a pointer that does not keep its value alive.
    Weak,
    Mutex,
    MutexGuard,
    RwLock,
    RwLockReadGuard,
    RwLockWriteGuard,
    PoisonError,
    TryLockError,
    Instant,
    SystemTime,
    SystemTimeError,
    /// `std::hash::DefaultHasher`, SipHash-1-3 with the keys `DefaultHasher::new` gives it.
    DefaultHasher,
    /// `std::hash::RandomState`, whose maps keep their entries in the order they were inserted.
    RandomState,
    /// `core::hash::BuildHasherDefault<H>`, which makes each hasher with `H::default()`.
    BuildHasherDefault,
    Cell,
    RefCell,
    /// `core::cell::Ref`, the guard of a shared borrow of a `RefCell`.
    Ref,
    /// `core::cell::RefMut`, the guard of a mutable borrow of a `RefCell`.
    RefMut,
    MaybeUninit,
    /// `mem::ManuallyDrop`: the value it holds, whose drop glue never runs.
    ManuallyDrop,
    /// `process::ExitCode`, the status a `main` ends the process with.
    ExitCode,
    /// `core::fmt::Arguments`, the value `format_args!` builds.
    FmtArguments,
    /// `core::fmt::rt::Argument`, one formatted argument.
    FmtArgument,
    ParseIntError,
    /// `str::Utf8Error`: where bytes stop being UTF-8.
    Utf8Error,
    /// `string::FromUtf8Error`: the bytes that are not UTF-8, and where they stop being.
    FromUtf8Error,
    TryFromIntError,
    /// `char::CharTryFromError`: a `u32` that is no `char`.
    CharTryFromError,
    Duration,
    ParseFloatError,
    ParseBoolError,
    ParseCharError,
    Ordering,
    /// `fmt::Alignment`.
    Alignment,
    AssertKind,
    Chars,
    CharToLowercase,
    CharToUppercase,
    RangeFull,
    PhantomData,
    Future,
    Context,
    Waker,
    Poll,
    /// `core::ops::Bound`, one end of a range.
    Bound,
    /// `alloc::borrow::Cow` of anything but `str`, which is its text: its arguments are the type
    /// it borrows and the type that owns one.
    Cow,
    /// The runtime's range a value the standard library takes as `impl RangeBounds<T>` is made:
    /// a type of the IR's alone, whose argument is `T`.
    RangeView,
    Pin,
    VecSplice,
    Windows,
    Chunks,
    CharIndices,
    Bytes,
    StrSplit,
    SplitWhitespace,
    Lines,
    FmtError,
    Formatter,
    /// The builders a `Formatter` gives for writing a value's `Debug` by its parts.
    DebugStruct,
    DebugTuple,
    DebugList,
    DebugSet,
    DebugMap,
    HashMap,
    HashSet,
    BTreeMap,
    BTreeSet,
    VecDeque,
    BinaryHeap,
    Reverse,
    HashMapIntoIter,
    HashMapIter,
    MapValues,
    MapKeys,
    BTreeMapRange,
    HashEntry(EntryVariant),
    BTreeEntry(EntryVariant),
    RangeTo,
    RangeToInclusive,
    Peekable,
    /// `TypeId`: the identity of a type, as the text that names it.
    TypeId,
    /// `mem::Discriminant` of an enum: its variant's discriminant, as the integer the enum's
    /// discriminants are.
    Discriminant,
    /// An iterator of the standard library that has no type of its own here. Its first
    /// argument is the type of its items, then the types `StdIterator::named_types` names,
    /// then the types of the values it owns, which are dropped with it.
    Iterated(iterator_type::StdIterator),
    /// Any other iterator of the standard library, which cannot be cloned: a draining or a
    /// mutably borrowing one. Its first argument is the type of its items; the rest are the
    /// types of the values it owns.
    Iterator,
}

impl StdType {
    /// The type a definition path names.
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::option::Option" => Self::Option,
            "core::result::Result" => Self::Result,
            "alloc::string::String" => Self::String,
            "core::any::TypeId" => Self::TypeId,
            "core::mem::Discriminant" => Self::Discriminant,
            "alloc::vec::Vec" => Self::Vec,
            "core::slice::iter::Iter" => Self::SliceIter,
            "core::slice::iter::IterMut" => Self::SliceIterMut,
            "core::option::Iter" => Self::OptionIter,
            "core::ops::range::RangeInclusive" => Self::RangeInclusive,
            "core::ops::range::Range" => Self::Range,
            "core::ops::range::RangeFrom" => Self::RangeFrom,
            "alloc::boxed::Box" => Self::Box,
            "alloc::rcs::rc::Rc" | "alloc::rcs::arc::Arc" => Self::Rc,
            "alloc::rcs::rc::Weak" | "alloc::rcs::arc::Weak" => Self::Weak,
            "std::sync::poison::mutex::Mutex" => Self::Mutex,
            "std::sync::poison::mutex::MutexGuard" => Self::MutexGuard,
            "std::sync::poison::rwlock::RwLock" => Self::RwLock,
            "std::sync::poison::rwlock::RwLockReadGuard" => Self::RwLockReadGuard,
            "std::sync::poison::rwlock::RwLockWriteGuard" => Self::RwLockWriteGuard,
            "std::sync::poison::PoisonError" => Self::PoisonError,
            "std::sync::poison::TryLockError" => Self::TryLockError,
            "std::time::Instant" => Self::Instant,
            "std::time::SystemTime" => Self::SystemTime,
            "std::time::SystemTimeError" => Self::SystemTimeError,
            "std::hash::random::DefaultHasher" => Self::DefaultHasher,
            "std::hash::random::RandomState" => Self::RandomState,
            "core::hash::BuildHasherDefault" => Self::BuildHasherDefault,
            "core::cell::Cell" => Self::Cell,
            "core::cell::RefCell" => Self::RefCell,
            "core::cell::Ref" => Self::Ref,
            "core::cell::RefMut" => Self::RefMut,
            "core::mem::maybe_uninit::MaybeUninit" => Self::MaybeUninit,
            "core::mem::manually_drop::ManuallyDrop" => Self::ManuallyDrop,
            "std::process::ExitCode" => Self::ExitCode,
            "core::fmt::Arguments" => Self::FmtArguments,
            "core::fmt::rt::Argument" => Self::FmtArgument,
            "core::num::error::ParseIntError" => Self::ParseIntError,
            "core::str::error::Utf8Error" => Self::Utf8Error,
            "alloc::string::FromUtf8Error" => Self::FromUtf8Error,
            "core::num::error::TryFromIntError" => Self::TryFromIntError,
            "core::char::convert::CharTryFromError" => Self::CharTryFromError,
            "core::time::Duration" => Self::Duration,
            "core::num::float_parse::ParseFloatError" => Self::ParseFloatError,
            "core::str::error::ParseBoolError" => Self::ParseBoolError,
            "core::char::convert::ParseCharError" => Self::ParseCharError,
            "core::cmp::Ordering" => Self::Ordering,
            "core::fmt::Alignment" | "core::fmt::rt::Alignment" => Self::Alignment,
            "core::panicking::AssertKind" => Self::AssertKind,
            "core::str::iter::Chars" => Self::Chars,
            "core::char::ToLowercase" => Self::CharToLowercase,
            "core::char::ToUppercase" => Self::CharToUppercase,
            "core::ops::range::RangeFull" => Self::RangeFull,
            "core::marker::PhantomData" => Self::PhantomData,
            "core::future::ResumeTy" | "core::task::wake::Context" => Self::Context,
            "core::task::wake::Waker" => Self::Waker,
            "core::task::poll::Poll" => Self::Poll,
            "core::ops::range::Bound" => Self::Bound,
            "alloc::borrow::Cow" => Self::Cow,
            "core::pin::Pin" => Self::Pin,
            "alloc::vec::splice::Splice" => Self::VecSplice,
            "core::slice::iter::Windows" => Self::Windows,
            "core::slice::iter::Chunks" => Self::Chunks,
            "core::str::iter::CharIndices" => Self::CharIndices,
            "core::str::iter::Bytes" => Self::Bytes,
            "core::str::iter::Split" => Self::StrSplit,
            "core::str::iter::SplitWhitespace" => Self::SplitWhitespace,
            "core::str::iter::Lines" => Self::Lines,
            "core::fmt::Error" => Self::FmtError,
            "core::fmt::Formatter" => Self::Formatter,
            "core::fmt::builders::DebugStruct" => Self::DebugStruct,
            "core::fmt::builders::DebugTuple" => Self::DebugTuple,
            "core::fmt::builders::DebugList" => Self::DebugList,
            "core::fmt::builders::DebugSet" => Self::DebugSet,
            "core::fmt::builders::DebugMap" => Self::DebugMap,
            "std::collections::HashMap" | "std::collections::hash::map::HashMap" => Self::HashMap,
            "std::collections::HashSet" | "std::collections::hash::set::HashSet" => Self::HashSet,
            "std::collections::BTreeMap" | "alloc::collections::btree::map::BTreeMap" => {
                Self::BTreeMap
            }
            "std::collections::BTreeSet" | "alloc::collections::btree::set::BTreeSet" => {
                Self::BTreeSet
            }
            "std::collections::VecDeque" | "alloc::collections::vec_deque::VecDeque" => {
                Self::VecDeque
            }
            "std::collections::BinaryHeap" | "alloc::collections::binary_heap::BinaryHeap" => {
                Self::BinaryHeap
            }
            "core::cmp::Reverse" => Self::Reverse,
            "std::collections::hash::map::IntoIter"
            | "alloc::collections::btree::map::IntoIter" => Self::HashMapIntoIter,
            "std::collections::hash::map::Iter" | "alloc::collections::btree::map::Iter" => {
                Self::HashMapIter
            }
            "std::collections::hash::map::Values"
            | "std::collections::hash::map::IntoValues"
            | "alloc::collections::btree::map::Values"
            | "alloc::collections::btree::map::IntoValues" => Self::MapValues,
            "std::collections::hash::map::Keys"
            | "std::collections::hash::map::IntoKeys"
            | "alloc::collections::btree::map::Keys"
            | "alloc::collections::btree::map::IntoKeys" => Self::MapKeys,
            "alloc::collections::btree::map::Range" => Self::BTreeMapRange,
            "std::collections::hash::map::Entry" => Self::HashEntry(EntryVariant::Entry),
            "std::collections::hash::map::OccupiedEntry" => Self::HashEntry(EntryVariant::Occupied),
            "std::collections::hash::map::VacantEntry" => Self::HashEntry(EntryVariant::Vacant),
            "alloc::collections::btree::map::entry::Entry" => Self::BTreeEntry(EntryVariant::Entry),
            "alloc::collections::btree::map::entry::OccupiedEntry" => {
                Self::BTreeEntry(EntryVariant::Occupied)
            }
            "alloc::collections::btree::map::entry::VacantEntry" => {
                Self::BTreeEntry(EntryVariant::Vacant)
            }
            "core::ops::range::RangeTo" => Self::RangeTo,
            "core::ops::range::RangeToInclusive" => Self::RangeToInclusive,
            "core::iter::adapters::peekable::Peekable" => Self::Peekable,
            _ => return None,
        })
    }
}

/// A trait of the standard library.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum StdTrait {
    Fmt(FmtTrait),
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Hasher,
    /// `BuildHasher`: what a hash map makes its hashers with.
    BuildHasher,
    Default,
    StructuralPartialEq,
    TrivialClone,
    Iterator,
    Sized,
    MetaSized,
    /// The trait that overloads a binary operator: `Add`, `BitAnd`.
    Binary(BinaryOp),
    /// The trait of a compound assignment: `AddAssign`.
    Assign(BinaryOp),
    /// `Neg` or `Not`.
    Unary(UnaryOp),
    Deref,
    DerefMut,
    Index,
    IndexMut,
    From,
    FromStr,
    TryFrom,
    Into,
    TryInto,
    IntoIterator,
    FromIterator,
    Drop,
    Future,
    Fn,
    FnMut,
    FnOnce,
    Error,
    Destruct,
    Send,
    Sync,
    Unpin,
    Any,
    /// `ConstParamTy_`: what a type of const parameters is.
    ConstParamTy,
    /// `DerefPure`: a `Deref` a deref pattern may call, which says nothing at run time.
    DerefPure,
    /// A trait that borrows one type as another: `AsRef`, `Borrow` and their mutable kin.
    View(ViewTrait),
    ToString,
    ToOwned,
    DoubleEndedIterator,
    ExactSizeIterator,
    Sum,
    Product,
    Extend,
    /// `RangeBounds`: the two ends of a range, which a range or a pair of bounds gives.
    RangeBounds,
}

/// A function, method or constructor of the standard library.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum StdItem {
    Any(AnyFunction),
    Cell(CellFunction),
    Char(CharFunction),
    Clone(CloneFunction),
    Collection(CollectionFunction),
    Cmp(CmpFunction),
    Duration(DurationFunction),
    Fmt(FmtFunction),
    Future(FutureFunction),
    Hint(HintFunction),
    Iter(IterFunction),
    Mem(MemFunction),
    Num(NumFunction),
    OptionResult(OptionResultFunction),
    Ops(OpsFunction),
    Panic(PanicFunction),
    Range(RangeFunction),
    Slice(SliceFunction),
    String(StringFunction),
    Vec(VecFunction),
    Library(LibraryFunction),
    CollectionMethod(CollectionCall),
}

impl StdItem {
    /// The item a definition path names.
    pub fn parse(path: &str) -> Option<Self> {
        AnyFunction::parse(path)
            .map(Self::Any)
            .or_else(|| CellFunction::parse(path).map(Self::Cell))
            .or_else(|| CharFunction::parse(path).map(Self::Char))
            .or_else(|| {
                FmtFunction::parse(path)
                    .map(Self::Fmt)
                    .or_else(|| CloneFunction::parse(path).map(Self::Clone))
                    .or_else(|| CollectionFunction::parse(path).map(Self::Collection))
                    .or_else(|| CmpFunction::parse(path).map(Self::Cmp))
                    .or_else(|| DurationFunction::parse(path).map(Self::Duration))
                    .or_else(|| FutureFunction::parse(path).map(Self::Future))
                    .or_else(|| HintFunction::parse(path).map(Self::Hint))
                    .or_else(|| StringFunction::parse(path).map(Self::String))
                    .or_else(|| VecFunction::parse(path).map(Self::Vec))
                    .or_else(|| IterFunction::parse(path).map(Self::Iter))
                    .or_else(|| MemFunction::parse(path).map(Self::Mem))
                    .or_else(|| NumFunction::parse(path).map(Self::Num))
                    .or_else(|| OptionResultFunction::parse(path).map(Self::OptionResult))
                    .or_else(|| OpsFunction::parse(path).map(Self::Ops))
                    .or_else(|| PanicFunction::parse(path).map(Self::Panic))
                    .or_else(|| RangeFunction::parse(path).map(Self::Range))
                    .or_else(|| SliceFunction::parse(path).map(Self::Slice))
                    .or_else(|| LibraryFunction::parse(path).map(Self::Library))
                    .or_else(|| CollectionCall::parse(path).map(Self::CollectionMethod))
            })
    }
}
