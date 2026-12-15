//! Trait record member names.

use rydshift_ir::call::TraitId;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;

use super::super::super::TsCodegen;
use super::super::super::names::value_case;
use super::super::super::runtime::fmt::fmt_record;
use super::super::super::runtime::trait_records::{IteratorSupertrait, TraitRecordMember};

impl TsCodegen<'_, '_> {
    pub(crate) fn vtable_member(&self, trait_id: TraitId, span: SpanId) -> Option<String> {
        match trait_id {
            TraitId::User(symbol) => self.krate.symbols.get(symbol).map(|item| item.name.clone()),
            TraitId::Std(StdTrait::Fmt(formatting)) => {
                Some(fmt_record(formatting).as_str().to_string())
            }
            TraitId::Std(StdTrait::Error) => Some(TraitRecordMember::Error.as_str().to_string()),
            TraitId::Std(StdTrait::Future) => Some(TraitRecordMember::Future.as_str().to_string()),
            TraitId::Std(StdTrait::Any) => Some(TraitRecordMember::Any.as_str().to_string()),
            TraitId::Std(StdTrait::Hasher) => Some(TraitRecordMember::Hasher.as_str().to_string()),
            TraitId::Std(StdTrait::Iterator) => {
                Some(IteratorSupertrait::Iterator.as_str().to_string())
            }
            TraitId::Std(StdTrait::DoubleEndedIterator) => {
                Some(IteratorSupertrait::DoubleEnded.as_str().to_string())
            }
            TraitId::Std(StdTrait::ExactSizeIterator) => {
                Some(IteratorSupertrait::ExactSize.as_str().to_string())
            }
            TraitId::Std(StdTrait::IoWrite) => {
                Some(TraitRecordMember::IoWrite.as_str().to_string())
            }
            TraitId::Std(StdTrait::IoRead) => Some(TraitRecordMember::IoRead.as_str().to_string()),
            TraitId::Std(StdTrait::BufRead) => {
                Some(TraitRecordMember::BufRead.as_str().to_string())
            }
            TraitId::Std(StdTrait::Seek) => Some(TraitRecordMember::Seek.as_str().to_string()),
            TraitId::Std(StdTrait::FmtWrite) => {
                Some(TraitRecordMember::FmtWrite.as_str().to_string())
            }
            TraitId::Std(StdTrait::View(view)) => {
                Some(TraitRecordMember::of_view(view).as_str().to_string())
            }
            TraitId::Std(StdTrait::ToString) => {
                Some(TraitRecordMember::ToString.as_str().to_string())
            }
            TraitId::Std(StdTrait::PartialEq) => {
                Some(TraitRecordMember::PartialEq.as_str().to_string())
            }
            TraitId::Std(StdTrait::PartialOrd) => {
                Some(TraitRecordMember::PartialOrd.as_str().to_string())
            }
            TraitId::Std(StdTrait::Deref) => Some(TraitRecordMember::Deref.as_str().to_string()),
            TraitId::Std(StdTrait::DerefMut) => {
                Some(TraitRecordMember::DerefMut.as_str().to_string())
            }
            TraitId::Std(StdTrait::Index) => Some(TraitRecordMember::Index.as_str().to_string()),
            TraitId::Std(StdTrait::IndexMut) => {
                Some(TraitRecordMember::IndexMut.as_str().to_string())
            }
            // A compound assignment's object holds its record by the trait's name, apart from the
            // method the record spreads.
            TraitId::Std(StdTrait::Assign(op)) => {
                TraitRecordMember::of_binary(op).map(|member| format!("{}Assign", member.as_str()))
            }
            TraitId::Std(StdTrait::BuildHasher) => {
                Some(TraitRecordMember::BuildHasher.as_str().to_string())
            }
            TraitId::Std(StdTrait::Descriptor(descriptor)) => Some(
                TraitRecordMember::Descriptor(descriptor)
                    .as_str()
                    .to_string(),
            ),
            TraitId::Std(
                StdTrait::Clone
                | StdTrait::Copy
                | StdTrait::Eq
                | StdTrait::Ord
                | StdTrait::Hash
                | StdTrait::Default
                | StdTrait::StructuralPartialEq
                | StdTrait::TrivialClone
                | StdTrait::Freeze
                | StdTrait::Tuple
                | StdTrait::FusedIterator
                | StdTrait::TrustedLen
                | StdTrait::Sized
                | StdTrait::MetaSized
                | StdTrait::Send
                | StdTrait::UnwindSafe
                | StdTrait::RefUnwindSafe
                | StdTrait::Sync
                | StdTrait::Unpin
                | StdTrait::ConstParamTy
                | StdTrait::DerefPure
                | StdTrait::AtomicPrimitive
                | StdTrait::Termination
                | StdTrait::Wake
                | StdTrait::LocalWake
                | StdTrait::Binary(_)
                | StdTrait::Unary(_)
                | StdTrait::From
                | StdTrait::FromStr
                | StdTrait::TryFrom
                | StdTrait::Into
                | StdTrait::TryInto
                | StdTrait::IntoIterator
                | StdTrait::FromIterator
                | StdTrait::Drop
                | StdTrait::Try
                | StdTrait::FromResidual
                | StdTrait::Residual
                | StdTrait::Fn
                | StdTrait::FnMut
                | StdTrait::FnOnce
                | StdTrait::Destruct
                | StdTrait::ToOwned
                | StdTrait::Sum
                | StdTrait::Product
                | StdTrait::Extend
                | StdTrait::RangeBounds
                | StdTrait::SliceIndex,
            ) => {
                self.error(span, "rydshift: a standard trait cannot be a vtable member");
                None
            }
        }
    }

    pub(crate) fn trait_record_member(&self, trait_id: TraitId, span: SpanId) -> Option<String> {
        let member = match trait_id {
            TraitId::User(symbol) => {
                let Some(symbol) = self.krate.symbols.get(symbol) else {
                    self.error(span, "rydshift: trait record member has no declaration");
                    return None;
                };
                return Some(value_case(&symbol.name));
            }
            TraitId::Std(StdTrait::Fmt(formatting)) => fmt_record(formatting).as_str(),
            TraitId::Std(StdTrait::FmtWrite) => TraitRecordMember::FmtWrite.as_str(),
            TraitId::Std(StdTrait::IoWrite) => TraitRecordMember::IoWrite.as_str(),
            TraitId::Std(StdTrait::IoRead) => TraitRecordMember::IoRead.as_str(),
            TraitId::Std(StdTrait::BufRead) => TraitRecordMember::BufRead.as_str(),
            TraitId::Std(StdTrait::Seek) => TraitRecordMember::Seek.as_str(),
            TraitId::Std(StdTrait::Error) => TraitRecordMember::Error.as_str(),
            TraitId::Std(StdTrait::Clone) => TraitRecordMember::Clone.as_str(),
            TraitId::Std(StdTrait::Copy) => TraitRecordMember::Copy.as_str(),
            TraitId::Std(StdTrait::PartialEq) => TraitRecordMember::PartialEq.as_str(),
            TraitId::Std(StdTrait::PartialOrd) => TraitRecordMember::PartialOrd.as_str(),
            TraitId::Std(StdTrait::Ord) => TraitRecordMember::Ord.as_str(),
            TraitId::Std(StdTrait::Hash) => TraitRecordMember::Hash.as_str(),
            TraitId::Std(StdTrait::Hasher) => TraitRecordMember::Hasher.as_str(),
            TraitId::Std(StdTrait::BuildHasher) => TraitRecordMember::BuildHasher.as_str(),
            TraitId::Std(StdTrait::Deref) => TraitRecordMember::Deref.as_str(),
            TraitId::Std(StdTrait::Index) => TraitRecordMember::Index.as_str(),
            TraitId::Std(StdTrait::Default) => TraitRecordMember::Default.as_str(),
            TraitId::Std(StdTrait::FromStr) => TraitRecordMember::FromStr.as_str(),
            TraitId::Std(StdTrait::Future) => TraitRecordMember::Future.as_str(),
            TraitId::Std(StdTrait::Any) => TraitRecordMember::Any.as_str(),
            TraitId::Std(StdTrait::Termination) => TraitRecordMember::Termination.as_str(),
            TraitId::Std(StdTrait::Wake) => TraitRecordMember::Wake.as_str(),
            TraitId::Std(StdTrait::LocalWake) => TraitRecordMember::LocalWake.as_str(),
            TraitId::Std(StdTrait::Descriptor(descriptor)) => {
                TraitRecordMember::Descriptor(descriptor).as_str()
            }
            TraitId::Std(StdTrait::SliceIndex) => TraitRecordMember::SliceIndex.as_str(),
            TraitId::Std(StdTrait::IntoIterator) => TraitRecordMember::IntoIterator.as_str(),
            TraitId::Std(StdTrait::Unary(op)) => TraitRecordMember::of_unary(op).as_str(),
            TraitId::Std(StdTrait::Binary(op)) => match TraitRecordMember::of_binary(op) {
                Some(member) => member.as_str(),
                None => {
                    self.error(
                        span,
                        "rydshift: an operator's object of an operator no trait overloads",
                    );
                    return None;
                }
            },
            TraitId::Std(StdTrait::Iterator) => IteratorSupertrait::Iterator.as_str(),
            TraitId::Std(StdTrait::DoubleEndedIterator) => IteratorSupertrait::DoubleEnded.as_str(),
            TraitId::Std(StdTrait::ExactSizeIterator) => IteratorSupertrait::ExactSize.as_str(),
            // A supertrait whose object a trait object holds is held by an impl's record under
            // the member its object's vtable holds it by.
            TraitId::Std(StdTrait::View(view)) => TraitRecordMember::of_view(view).as_str(),
            TraitId::Std(StdTrait::ToString) => TraitRecordMember::ToString.as_str(),
            TraitId::Std(StdTrait::DerefMut) => TraitRecordMember::DerefMut.as_str(),
            TraitId::Std(StdTrait::IndexMut) => TraitRecordMember::IndexMut.as_str(),
            TraitId::Std(StdTrait::Assign(_)) => return self.vtable_member(trait_id, span),
            TraitId::Std(StdTrait::From) => TraitRecordMember::From.as_str(),
            TraitId::Std(StdTrait::TryFrom) => TraitRecordMember::TryFrom.as_str(),
            TraitId::Std(StdTrait::Into) => TraitRecordMember::Into.as_str(),
            TraitId::Std(StdTrait::TryInto) => TraitRecordMember::TryInto.as_str(),
            TraitId::Std(StdTrait::FromIterator) => TraitRecordMember::FromIterator.as_str(),
            TraitId::Std(StdTrait::Try) => TraitRecordMember::Try.as_str(),
            TraitId::Std(StdTrait::FromResidual) => TraitRecordMember::FromResidual.as_str(),
            TraitId::Std(StdTrait::Residual) => TraitRecordMember::Residual.as_str(),
            TraitId::Std(StdTrait::ToOwned) => TraitRecordMember::ToOwned.as_str(),
            TraitId::Std(StdTrait::Sum) => TraitRecordMember::Sum.as_str(),
            TraitId::Std(StdTrait::Product) => TraitRecordMember::Product.as_str(),
            TraitId::Std(StdTrait::Extend) => TraitRecordMember::Extend.as_str(),
            TraitId::Std(StdTrait::RangeBounds) => TraitRecordMember::RangeBounds.as_str(),
            TraitId::Std(
                StdTrait::Eq
                | StdTrait::StructuralPartialEq
                | StdTrait::TrivialClone
                | StdTrait::Freeze
                | StdTrait::Tuple
                | StdTrait::FusedIterator
                | StdTrait::TrustedLen
                | StdTrait::Sized
                | StdTrait::MetaSized
                | StdTrait::Send
                | StdTrait::UnwindSafe
                | StdTrait::RefUnwindSafe
                | StdTrait::Sync
                | StdTrait::Unpin
                | StdTrait::ConstParamTy
                | StdTrait::DerefPure
                | StdTrait::AtomicPrimitive
                | StdTrait::Drop
                | StdTrait::Fn
                | StdTrait::FnMut
                | StdTrait::FnOnce
                | StdTrait::Destruct,
            ) => {
                self.error(span, "rydshift: trait has no runtime record member");
                return None;
            }
        };
        Some(member.to_string())
    }
}

pub(crate) fn runtime_bound(trait_id: TraitId) -> bool {
    matches!(
        trait_id,
        TraitId::User(_)
            | TraitId::Std(
                StdTrait::Fmt(_)
                    | StdTrait::FmtWrite
                    | StdTrait::IoWrite
                    | StdTrait::IoRead
                    | StdTrait::BufRead
                    | StdTrait::Seek
                    | StdTrait::Copy
                    | StdTrait::Clone
                    | StdTrait::PartialEq
                    | StdTrait::PartialOrd
                    | StdTrait::Ord
                    | StdTrait::Hash
                    | StdTrait::Hasher
                    | StdTrait::BuildHasher
                    | StdTrait::Default
                    | StdTrait::Iterator
                    | StdTrait::IntoIterator
                    | StdTrait::Binary(_)
                    | StdTrait::Assign(_)
                    | StdTrait::Unary(_)
                    | StdTrait::Index
                    | StdTrait::SliceIndex
                    | StdTrait::From
                    | StdTrait::Into
                    | StdTrait::FromStr
                    | StdTrait::Error
                    | StdTrait::Future
                    | StdTrait::Any
                    | StdTrait::View(_)
                    | StdTrait::ToString
                    | StdTrait::ToOwned
                    | StdTrait::DoubleEndedIterator
                    | StdTrait::ExactSizeIterator
                    | StdTrait::Sum
                    | StdTrait::Product
                    | StdTrait::Extend
                    | StdTrait::RangeBounds
                    | StdTrait::Deref
                    | StdTrait::DerefMut
                    | StdTrait::IndexMut
                    | StdTrait::TryFrom
                    | StdTrait::TryInto
                    | StdTrait::FromIterator
                    | StdTrait::Termination
                    | StdTrait::Wake
                    | StdTrait::LocalWake
                    | StdTrait::Descriptor(_)
                    | StdTrait::Try
                    | StdTrait::FromResidual
                    | StdTrait::Residual
            )
    )
}

/// Whether a bound by `trait_id` on a type parameter is handed as a dictionary: what a
/// generic item is called with, and what it declares a parameter for.
pub(crate) fn runtime_dictionary(trait_id: TraitId) -> bool {
    match trait_id {
        TraitId::User(_) => true,
        TraitId::Std(
            StdTrait::Copy
            | StdTrait::From
            | StdTrait::Into
            | StdTrait::FromStr
            | StdTrait::Iterator
            | StdTrait::IntoIterator
            | StdTrait::Clone
            | StdTrait::PartialEq
            | StdTrait::PartialOrd
            | StdTrait::Ord
            | StdTrait::Hash
            | StdTrait::Hasher
            | StdTrait::BuildHasher
            | StdTrait::Default
            | StdTrait::Binary(_)
            | StdTrait::Assign(_)
            | StdTrait::Unary(_)
            | StdTrait::Index
            | StdTrait::Future
            | StdTrait::Fmt(_)
            | StdTrait::FmtWrite
            | StdTrait::IoWrite
            | StdTrait::IoRead
            | StdTrait::BufRead
            | StdTrait::Seek
            | StdTrait::Any
            | StdTrait::View(_)
            | StdTrait::ToString
            | StdTrait::ToOwned
            | StdTrait::DoubleEndedIterator
            | StdTrait::ExactSizeIterator
            | StdTrait::Sum
            | StdTrait::Product
            | StdTrait::Extend
            | StdTrait::RangeBounds
            | StdTrait::SliceIndex
            | StdTrait::Termination
            | StdTrait::Wake
            | StdTrait::LocalWake
            | StdTrait::Descriptor(_)
            | StdTrait::Deref
            | StdTrait::DerefMut
            | StdTrait::IndexMut
            | StdTrait::TryFrom
            | StdTrait::TryInto
            | StdTrait::FromIterator
            | StdTrait::Error
            | StdTrait::Try
            | StdTrait::FromResidual
            | StdTrait::Residual,
        ) => true,
        TraitId::Std(
            StdTrait::Eq
            | StdTrait::StructuralPartialEq
            | StdTrait::TrivialClone
            | StdTrait::Sized
            | StdTrait::MetaSized
            | StdTrait::Send
            | StdTrait::UnwindSafe
            | StdTrait::RefUnwindSafe
            | StdTrait::Sync
            | StdTrait::Unpin
            | StdTrait::ConstParamTy
            | StdTrait::DerefPure
            | StdTrait::AtomicPrimitive
            | StdTrait::Freeze
            | StdTrait::Tuple
            | StdTrait::FusedIterator
            | StdTrait::TrustedLen
            | StdTrait::Drop
            | StdTrait::Fn
            | StdTrait::FnMut
            | StdTrait::FnOnce
            | StdTrait::Destruct,
        ) => false,
    }
}
