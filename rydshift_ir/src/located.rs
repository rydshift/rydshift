//! The location a call hands what a back end lowers it to: the runtime of each back end models a
//! trait whose standard impls track their caller as one whose methods take a location.

use crate::call::{Call, CallItem, StdTraitMethodName, TraitMethodId};
use crate::operator::{BinaryOp, UnaryOp};
use crate::std_item::StdItem;
use crate::std_item::clone::CloneFunction;
use crate::std_item::cmp::CmpFunction;
use crate::std_item::ops::OpsFunction;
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
        CallItem::TraitMethod {
            method: TraitMethodId::Std(method),
            ..
        } => match method.method {
            StdTraitMethodName::Index | StdTraitMethodName::IndexMut => Reached::Located,
            StdTraitMethodName::From
            | StdTraitMethodName::Into
            | StdTraitMethodName::Deref
            | StdTraitMethodName::DerefMut
            | StdTraitMethodName::TryFrom
            | StdTraitMethodName::TryInto
            | StdTraitMethodName::IntoIterator
            | StdTraitMethodName::FromIterator
            | StdTraitMethodName::Hash
            | StdTraitMethodName::FromStr
            | StdTraitMethodName::Format(_)
            | StdTraitMethodName::View(_)
            | StdTraitMethodName::ToString
            | StdTraitMethodName::ToOwned
            | StdTraitMethodName::Sum
            | StdTraitMethodName::Product
            | StdTraitMethodName::Extend
            | StdTraitMethodName::TypeId
            | StdTraitMethodName::Source
            | StdTraitMethodName::Hasher(_)
            | StdTraitMethodName::Write(_)
            | StdTraitMethodName::IoWrite(_)
            | StdTraitMethodName::RangeBounds(_) => Reached::Unlocated,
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
            | StdItem::Num(_)
            | StdItem::OptionResult(_)
            | StdItem::Panic(_)
            | StdItem::Range(_)
            | StdItem::Slice(_)
            | StdItem::String(_)
            | StdItem::Vec(_)
            | StdItem::Library(_)
            | StdItem::CollectionMethod(_)
            | StdItem::Thread(_)
            | StdItem::Sync(_)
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
