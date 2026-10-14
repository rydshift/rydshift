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
pub mod hint;
pub mod iter;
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
pub mod vec;
pub mod web;

use super::operator::{BinaryOp, UnaryOp};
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
use vec::VecFunction;
use web::WebFunction;

/// A type of the standard library.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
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
    HashSetIter,
    BTreeMapRange,
    HashEntry,
    BTreeEntry,
    RangeTo,
    RangeToInclusive,
    Peekable,
    /// Any other iterator of the standard library: an adapter, a draining or an owning
    /// iterator. Its first argument is the type of its items; the rest are the types of the
    /// values it owns, which are dropped with it.
    Iterator,
}

impl StdType {
    /// The type a definition path names.
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::option::Option" => Self::Option,
            "core::result::Result" => Self::Result,
            "alloc::string::String" => Self::String,
            "alloc::vec::Vec" => Self::Vec,
            "core::slice::iter::Iter" => Self::SliceIter,
            "core::slice::iter::IterMut" => Self::SliceIterMut,
            "core::option::Iter" => Self::OptionIter,
            "core::ops::range::RangeInclusive" => Self::RangeInclusive,
            "core::ops::range::Range" => Self::Range,
            "core::ops::range::RangeFrom" => Self::RangeFrom,
            "alloc::boxed::Box" => Self::Box,
            "alloc::rc::Rc" | "alloc::sync::Arc" => Self::Rc,
            "alloc::rc::Weak" | "alloc::sync::Weak" => Self::Weak,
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
            "std::collections::hash::set::Union"
            | "std::collections::hash::set::Intersection"
            | "std::collections::hash::set::Difference"
            | "std::collections::hash::set::SymmetricDifference"
            | "alloc::collections::btree::set::Union"
            | "alloc::collections::btree::set::Intersection"
            | "alloc::collections::btree::set::Difference"
            | "alloc::collections::btree::set::SymmetricDifference" => Self::HashSetIter,
            "alloc::collections::btree::map::Range" => Self::BTreeMapRange,
            "std::collections::hash::map::Entry" => Self::HashEntry,
            "alloc::collections::btree::map::entry::Entry" => Self::BTreeEntry,
            "core::ops::range::RangeTo" => Self::RangeTo,
            "core::ops::range::RangeToInclusive" => Self::RangeToInclusive,
            "core::iter::adapters::peekable::Peekable" => Self::Peekable,
            _ => return None,
        })
    }
}

/// A trait of the standard library.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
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
}

impl StdTrait {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::fmt::Display" => Self::Fmt(FmtTrait::Display),
            "core::fmt::Debug" => Self::Fmt(FmtTrait::Debug),
            "core::fmt::Octal" => Self::Fmt(FmtTrait::Octal),
            "core::fmt::LowerHex" => Self::Fmt(FmtTrait::LowerHex),
            "core::fmt::UpperHex" => Self::Fmt(FmtTrait::UpperHex),
            "core::fmt::Binary" => Self::Fmt(FmtTrait::Binary),
            "core::fmt::LowerExp" => Self::Fmt(FmtTrait::LowerExp),
            "core::fmt::UpperExp" => Self::Fmt(FmtTrait::UpperExp),
            "core::clone::Clone" => Self::Clone,
            "core::marker::Copy" => Self::Copy,
            "core::cmp::PartialEq" => Self::PartialEq,
            "core::cmp::Eq" => Self::Eq,
            "core::cmp::PartialOrd" => Self::PartialOrd,
            "core::cmp::Ord" => Self::Ord,
            "core::hash::Hash" => Self::Hash,
            "core::hash::Hasher" => Self::Hasher,
            "core::default::Default" => Self::Default,
            "core::marker::StructuralPartialEq" => Self::StructuralPartialEq,
            "core::clone::TrivialClone" => Self::TrivialClone,
            "core::iter::traits::iterator::Iterator" => Self::Iterator,
            "core::marker::Sized" => Self::Sized,
            "core::marker::MetaSized" => Self::MetaSized,
            "core::ops::arith::Add" => Self::Binary(BinaryOp::Add),
            "core::ops::arith::Sub" => Self::Binary(BinaryOp::Sub),
            "core::ops::arith::Mul" => Self::Binary(BinaryOp::Mul),
            "core::ops::arith::Div" => Self::Binary(BinaryOp::Div),
            "core::ops::arith::Rem" => Self::Binary(BinaryOp::Rem),
            "core::ops::bit::BitAnd" => Self::Binary(BinaryOp::BitAnd),
            "core::ops::bit::BitOr" => Self::Binary(BinaryOp::BitOr),
            "core::ops::bit::BitXor" => Self::Binary(BinaryOp::BitXor),
            "core::ops::bit::Shl" => Self::Binary(BinaryOp::Shl),
            "core::ops::bit::Shr" => Self::Binary(BinaryOp::Shr),
            "core::ops::arith::AddAssign" => Self::Assign(BinaryOp::Add),
            "core::ops::arith::SubAssign" => Self::Assign(BinaryOp::Sub),
            "core::ops::arith::MulAssign" => Self::Assign(BinaryOp::Mul),
            "core::ops::arith::DivAssign" => Self::Assign(BinaryOp::Div),
            "core::ops::arith::RemAssign" => Self::Assign(BinaryOp::Rem),
            "core::ops::bit::BitAndAssign" => Self::Assign(BinaryOp::BitAnd),
            "core::ops::bit::BitOrAssign" => Self::Assign(BinaryOp::BitOr),
            "core::ops::bit::BitXorAssign" => Self::Assign(BinaryOp::BitXor),
            "core::ops::bit::ShlAssign" => Self::Assign(BinaryOp::Shl),
            "core::ops::bit::ShrAssign" => Self::Assign(BinaryOp::Shr),
            "core::ops::arith::Neg" => Self::Unary(UnaryOp::Neg),
            "core::ops::bit::Not" => Self::Unary(UnaryOp::Not),
            "core::ops::deref::Deref" => Self::Deref,
            "core::ops::deref::DerefMut" => Self::DerefMut,
            "core::ops::index::Index" => Self::Index,
            "core::ops::index::IndexMut" => Self::IndexMut,
            "core::convert::From" => Self::From,
            "core::str::traits::FromStr" => Self::FromStr,
            "core::convert::TryFrom" => Self::TryFrom,
            "core::convert::Into" => Self::Into,
            "core::convert::TryInto" => Self::TryInto,
            "core::iter::traits::collect::IntoIterator" => Self::IntoIterator,
            "core::iter::traits::collect::FromIterator" => Self::FromIterator,
            "core::ops::drop::Drop" => Self::Drop,
            "core::future::future::Future" => Self::Future,
            "core::ops::function::Fn" => Self::Fn,
            "core::ops::function::FnMut" => Self::FnMut,
            "core::ops::function::FnOnce" => Self::FnOnce,
            "core::error::Error" => Self::Error,
            "core::marker::Destruct" => Self::Destruct,
            _ => return None,
        })
    }
}

/// A function, method or constructor of the standard library.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum StdItem {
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
    /// A function of the browser, which the `mirror` crate declares.
    Web(WebFunction),
}

impl StdItem {
    /// The item a definition path names.
    pub fn parse(path: &str) -> Option<Self> {
        CellFunction::parse(path)
            .map(Self::Cell)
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
                    .or_else(|| WebFunction::parse(path).map(Self::Web))
            })
    }
}
