//! The location a call hands what a back end lowers it to: the runtime of each back end models a
//! trait whose standard impls track their caller as one whose methods take a location.

use crate::call::std_methods::StdTraitMethodName;
use crate::call::{Call, CallItem, TraitMethodId};
use crate::operator::{BinaryOp, UnaryOp};
use crate::std_item::StdTrait;
use crate::std_item::clone::CloneFunction;
use crate::std_item::cmp::CmpFunction;
use crate::std_item::descriptors::DescriptorTrait;
use crate::std_item::item::StdItem;
use crate::std_item::ops::OpsFunction;
use crate::std_item::process::ProcessFunction;
use crate::symbol::CallerLocation;

/// What a call reaches in the runtime.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reached {
    /// A function, or an item of the crate's: handed what Rust hands it.
    Function,
    /// A trait's method the runtime takes a location for whichever impl meets it, because an
    /// impl of the standard library's tracks its caller.
    Located,
    /// A trait's method the runtime takes no location for: the runtime's own impls report where
    /// Rust's do without one.
    Unlocated,
}

/// What `call` hands: the location Rust hands the function it reaches; for a requirement that
/// takes one, the call's own site where Rust hands none, which an impl that tracks no caller
/// ignores; and nothing for a requirement that takes none.
pub fn handed_location(call: &Call) -> Option<CallerLocation> {
    match reached(&call.item) {
        Reached::Function => call.caller,
        Reached::Located => call.caller.or(call.site),
        Reached::Unlocated => None,
    }
}

/// What a call of `item` reaches in the runtime.
pub fn reached(item: &CallItem) -> Reached {
    match item {
        CallItem::Std(StdItem::Ops(function)) => ops_reached(*function),
        CallItem::Std(StdItem::Clone(function)) => match function {
            CloneFunction::Clone | CloneFunction::CloneFrom => Reached::Located,
            CloneFunction::Default => Reached::Unlocated,
        },
        CallItem::Std(StdItem::Cmp(function)) => cmp_reached(*function),
        // `BorrowedFd::borrow_raw` refuses -1 where its caller called it.
        CallItem::Std(StdItem::Process(ProcessFunction::BorrowedFdBorrowRaw)) => Reached::Function,
        CallItem::TraitMethod {
            method: TraitMethodId::Std(method),
            ..
        } => match method.method {
            StdTraitMethodName::Index | StdTraitMethodName::IndexMut => Reached::Located,
            // A conversion through a bound hands the impl it reaches its caller's location, which
            // the runtime takes beside the conversion without one.
            StdTraitMethodName::From
            | StdTraitMethodName::Into
            | StdTraitMethodName::TryFrom
            | StdTraitMethodName::TryInto
            | StdTraitMethodName::Descriptor(DescriptorTrait::FromRawFd) => Reached::Function,
            StdTraitMethodName::Deref
            | StdTraitMethodName::DerefMut
            | StdTraitMethodName::IntoIterator
            | StdTraitMethodName::FromIterator
            | StdTraitMethodName::Hash
            | StdTraitMethodName::FromStr
            | StdTraitMethodName::Format(_)
            | StdTraitMethodName::View(_)
            | StdTraitMethodName::ToString
            | StdTraitMethodName::ToOwned
            | StdTraitMethodName::CloneInto
            | StdTraitMethodName::Sum
            | StdTraitMethodName::Product
            | StdTraitMethodName::Extend
            | StdTraitMethodName::ExtendOne
            | StdTraitMethodName::ExtendReserve
            | StdTraitMethodName::TypeId
            | StdTraitMethodName::Source
            | StdTraitMethodName::Description
            | StdTraitMethodName::Cause
            | StdTraitMethodName::Hasher(_)
            | StdTraitMethodName::Write(_)
            | StdTraitMethodName::IoWrite(_)
            | StdTraitMethodName::IoRead(_)
            | StdTraitMethodName::BufRead(_)
            | StdTraitMethodName::Seek(_)
            | StdTraitMethodName::RangeBounds(_)
            | StdTraitMethodName::Report
            | StdTraitMethodName::Wake(_)
            | StdTraitMethodName::Descriptor(
                DescriptorTrait::AsFd
                | DescriptorTrait::AsRawFd
                | DescriptorTrait::IntoRawFd
                | DescriptorTrait::IsTerminal,
            )
            | StdTraitMethodName::BuildHasher
            | StdTraitMethodName::HashOne => Reached::Unlocated,
        },
        CallItem::Std(
            StdItem::Any(_)
            | StdItem::Cell(_)
            | StdItem::Char(_)
            | StdItem::Collection(_)
            | StdItem::Duration(_)
            | StdItem::Fmt(_)
            | StdItem::Future(_)
            | StdItem::Hint(_)
            | StdItem::Iter(_)
            | StdItem::Io(_)
            | StdItem::Layout(_)
            | StdItem::Mem(_)
            | StdItem::Net(_)
            | StdItem::Path(_)
            | StdItem::CStr(_)
            | StdItem::Env(_)
            | StdItem::Fs(_)
            | StdItem::Process(_)
            | StdItem::ProcMacro(_)
            | StdItem::Num(_)
            | StdItem::OptionResult(_)
            | StdItem::Panic(_)
            | StdItem::Range(_)
            | StdItem::Once(_)
            | StdItem::Slice(_)
            | StdItem::SliceRuns(_)
            | StdItem::String(_)
            | StdItem::Vec(_)
            | StdItem::Library(_)
            | StdItem::CollectionMethod(_)
            | StdItem::Thread(_)
            | StdItem::Sync(_)
            | StdItem::SyncOnce(_)
            | StdItem::Atomic(_)
            | StdItem::Unwind(_),
        )
        | CallItem::Function(_)
        | CallItem::TraitMethod {
            method: TraitMethodId::User(_),
            ..
        }
        | CallItem::Host(_) => Reached::Function,
    }
}

fn ops_reached(function: OpsFunction) -> Reached {
    match function {
        OpsFunction::Binary(op) => match op {
            BinaryOp::Add
            | BinaryOp::Sub
            | BinaryOp::Mul
            | BinaryOp::Div
            | BinaryOp::Rem
            | BinaryOp::Shl
            | BinaryOp::Shr
            | BinaryOp::Eq
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge => Reached::Located,
            BinaryOp::Ne | BinaryOp::BitAnd | BinaryOp::BitOr | BinaryOp::BitXor => {
                Reached::Unlocated
            }
        },
        OpsFunction::Assign(op) => match op {
            BinaryOp::Add
            | BinaryOp::Sub
            | BinaryOp::Mul
            | BinaryOp::Div
            | BinaryOp::Rem
            | BinaryOp::Shl
            | BinaryOp::Shr => Reached::Located,
            BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor
            | BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge => Reached::Unlocated,
        },
        OpsFunction::Unary(op) => match op {
            UnaryOp::Neg => Reached::Located,
            UnaryOp::Not => Reached::Unlocated,
        },
        OpsFunction::Index | OpsFunction::IndexMut => Reached::Located,
        OpsFunction::DerefMut | OpsFunction::AsRef => Reached::Unlocated,
    }
}

fn cmp_reached(function: CmpFunction) -> Reached {
    match function {
        CmpFunction::Clamp
        | CmpFunction::PartialEq
        | CmpFunction::PartialLt
        | CmpFunction::PartialLe
        | CmpFunction::PartialGt
        | CmpFunction::PartialGe
        | CmpFunction::PartialCmp => Reached::Located,
        CmpFunction::MinMethod
        | CmpFunction::MaxMethod
        | CmpFunction::PartialNe
        | CmpFunction::AssertReceiverIsTotalEq
        | CmpFunction::OrdCmp => Reached::Unlocated,
        CmpFunction::Max
        | CmpFunction::Min
        | CmpFunction::OrderingThen
        | CmpFunction::OrderingThenWith
        | CmpFunction::OrderingReverse
        | CmpFunction::OrderingIsLt
        | CmpFunction::OrderingIsLe
        | CmpFunction::OrderingIsGt
        | CmpFunction::OrderingIsGe
        | CmpFunction::OrderingIsEq
        | CmpFunction::OrderingIsNe
        | CmpFunction::DiscriminantValue => Reached::Function,
    }
}

/// Whether a call through a bound of a method of `trait_id` hands its caller's location to the
/// program's impl it reaches, which may track its caller though the trait's method does not, as
/// Rust's call of that impl after monomorphization does: the runtimes take the location beside
/// each of these traits' methods without one.
pub fn bound_hands_location(trait_id: StdTrait) -> bool {
    match trait_id {
        StdTrait::From
        | StdTrait::Into
        | StdTrait::TryFrom
        | StdTrait::TryInto
        | StdTrait::Descriptor(DescriptorTrait::FromRawFd) => true,
        StdTrait::Fmt(_)
        | StdTrait::Clone
        | StdTrait::Copy
        | StdTrait::PartialEq
        | StdTrait::Eq
        | StdTrait::PartialOrd
        | StdTrait::Ord
        | StdTrait::Hash
        | StdTrait::Hasher
        | StdTrait::FmtWrite
        | StdTrait::IoWrite
        | StdTrait::IoRead
        | StdTrait::BufRead
        | StdTrait::Seek
        | StdTrait::BuildHasher
        | StdTrait::Default
        | StdTrait::StructuralPartialEq
        | StdTrait::TrivialClone
        | StdTrait::Iterator
        | StdTrait::Freeze
        | StdTrait::Tuple
        | StdTrait::FusedIterator
        | StdTrait::TrustedLen
        | StdTrait::Sized
        | StdTrait::MetaSized
        | StdTrait::Binary(_)
        | StdTrait::Assign(_)
        | StdTrait::Unary(_)
        | StdTrait::Deref
        | StdTrait::DerefMut
        | StdTrait::Index
        | StdTrait::IndexMut
        | StdTrait::SliceIndex
        | StdTrait::FromStr
        | StdTrait::IntoIterator
        | StdTrait::FromIterator
        | StdTrait::Drop
        | StdTrait::Future
        | StdTrait::Try
        | StdTrait::Residual
        | StdTrait::FromResidual
        | StdTrait::Fn
        | StdTrait::FnMut
        | StdTrait::FnOnce
        | StdTrait::Error
        | StdTrait::Destruct
        | StdTrait::Send
        | StdTrait::Sync
        | StdTrait::UnwindSafe
        | StdTrait::RefUnwindSafe
        | StdTrait::Unpin
        | StdTrait::Any
        | StdTrait::ConstParamTy
        | StdTrait::DerefPure
        | StdTrait::View(_)
        | StdTrait::ToString
        | StdTrait::ToOwned
        | StdTrait::DoubleEndedIterator
        | StdTrait::ExactSizeIterator
        | StdTrait::Sum
        | StdTrait::Product
        | StdTrait::Extend
        | StdTrait::RangeBounds
        | StdTrait::AtomicPrimitive
        | StdTrait::Termination
        | StdTrait::Wake
        | StdTrait::LocalWake
        | StdTrait::Descriptor(
            DescriptorTrait::AsFd
            | DescriptorTrait::AsRawFd
            | DescriptorTrait::IntoRawFd
            | DescriptorTrait::IsTerminal,
        ) => false,
    }
}
