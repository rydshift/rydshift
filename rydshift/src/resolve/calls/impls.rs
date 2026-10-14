//! Trait implementations selected by standard-library calls.

use rustc_hir::def_id::DefId;
use rustc_middle::thir::ExprId;
use rustc_middle::ty::{GenericArgsRef, Ty, TyKind};

use super::super::body::BodyResolver;
use super::super::paths::std_path;
use crate::ir::call::Proof;
use crate::ir::std_item::char::CharFunction;
use crate::ir::std_item::clone::CloneFunction;
use crate::ir::std_item::cmp::CmpFunction;
use crate::ir::std_item::fmt::{BuilderMethod, DebugBuilder, FmtFunction, FmtTrait};
use crate::ir::std_item::future::FutureFunction;
use crate::ir::std_item::hint::HintFunction;
use crate::ir::std_item::mem::MemFunction;
use crate::ir::std_item::num::NumFunction;
use crate::ir::std_item::option_result::OptionResultFunction;
use crate::ir::std_item::panic::PanicFunction;
use crate::ir::std_item::range::RangeFunction;
use crate::ir::std_item::slice::SliceFunction;
use crate::ir::std_item::string::StringFunction;
use crate::ir::std_item::vec::VecFunction;
use crate::ir::std_item::{StdItem, StdTrait, StdType};

fn deref_is_erased<'tcx>(resolver: &BodyResolver<'_, 'tcx>, ty: Ty<'tcx>) -> bool {
    match ty.kind() {
        TyKind::Ref(..) => true,
        TyKind::Adt(adt, _) => matches!(
            StdType::parse(&std_path(resolver.resolver.tcx, adt.did())),
            Some(StdType::String | StdType::Vec | StdType::Box | StdType::Rc)
        ),
        _ => false,
    }
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The impls a std item's bounds select at this call.
    pub(super) fn std_impls(
        &mut self,
        item: StdItem,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        id: ExprId,
    ) -> Vec<Proof> {
        let span = self.thir[id].span;
        match item {
            StdItem::Future(FutureFunction::Poll) => generic_args
                .types()
                .next()
                .map(|future| self.prove(StdTrait::Future, future, &[], span))
                .into_iter()
                .collect(),
            StdItem::Future(
                FutureFunction::IntoFuture
                | FutureFunction::PinNewUnchecked
                | FutureFunction::GetContext
                | FutureFunction::WakerNoop
                | FutureFunction::ContextFromWaker
                | FutureFunction::ContextWaker
                | FutureFunction::WakerWake
                | FutureFunction::BoxPin
                | FutureFunction::PinAsMut
                | FutureFunction::ThreadYield,
            ) => Vec::new(),
            StdItem::Collection(function) => self.collection_impls(function, id, span),
            StdItem::CollectionMethod(call) => {
                self.collection_method_impls(call, generic_args, id, span)
            }
            StdItem::Duration(_) => Vec::new(),
            StdItem::Cell(function) => self.cell_impls(function, generic_args, span),
            StdItem::Char(
                CharFunction::IsAlphabetic
                | CharFunction::IsNumeric
                | CharFunction::IsAlphanumeric
                | CharFunction::IsWhitespace
                | CharFunction::IsUppercase
                | CharFunction::IsLowercase
                | CharFunction::IsAsciiDigit
                | CharFunction::IsAsciiAlphabetic
                | CharFunction::IsAsciiUppercase
                | CharFunction::IsAsciiLowercase
                | CharFunction::EqIgnoreAsciiCase
                | CharFunction::ToLowercase
                | CharFunction::ToUppercase
                | CharFunction::IsAsciiPunctuation
                | CharFunction::ToDigit
                | CharFunction::FromDigit
                | CharFunction::LenUtf8,
            ) => Vec::new(),
            StdItem::Clone(CloneFunction::Clone | CloneFunction::CloneFrom) => generic_args
                .types()
                .next()
                .map(|self_ty| self.prove(StdTrait::Clone, self_ty, &[], span))
                .into_iter()
                .collect(),
            StdItem::Clone(CloneFunction::Default) => {
                vec![self.prove(StdTrait::Default, self.thir[id].ty, &[], span)]
            }
            StdItem::Cmp(
                CmpFunction::Max
                | CmpFunction::Min
                | CmpFunction::MinMethod
                | CmpFunction::MaxMethod
                | CmpFunction::Clamp
                | CmpFunction::PartialLt
                | CmpFunction::PartialLe
                | CmpFunction::PartialGt
                | CmpFunction::PartialGe
                | CmpFunction::PartialCmp
                | CmpFunction::PartialEq
                | CmpFunction::PartialNe
                | CmpFunction::OrdCmp
                | CmpFunction::OrderingThen
                | CmpFunction::OrderingThenWith
                | CmpFunction::OrderingReverse
                | CmpFunction::OrderingIsLt
                | CmpFunction::OrderingIsLe
                | CmpFunction::OrderingIsGt
                | CmpFunction::OrderingIsGe
                | CmpFunction::OrderingIsEq
                | CmpFunction::OrderingIsNe
                | CmpFunction::DiscriminantValue,
            ) => self.call_proofs(def_id, generic_args, span),
            StdItem::Hint(HintFunction::BlackBox) | StdItem::Web(_) => Vec::new(),
            // These take nothing but their operands, and a record to order a key by.
            StdItem::Library(function) => generic_args
                .types()
                .nth(2)
                .filter(|_| function.orders_by_key())
                .map(|key| self.prove(StdTrait::Ord, key, &[], span))
                .into_iter()
                .collect(),
            // `Argument::new_debug<T: Debug>(&T)`: the bound is on `T`, which a
            // coercion to a trait object can hide behind the argument type.
            StdItem::Fmt(FmtFunction::ArgumentNew(_)) => {
                self.argument_new_proofs(def_id, generic_args, id, span)
            }
            StdItem::Fmt(
                FmtFunction::ArgumentsFromStr
                | FmtFunction::ArgumentCount
                | FmtFunction::Format
                | FmtFunction::Print
                | FmtFunction::Eprint
                | FmtFunction::MustUse
                | FmtFunction::ArgumentsAsStr
                | FmtFunction::Write(_)
                | FmtFunction::Formatter(_),
            ) => Vec::new(),
            // `entries<D: Debug, I>` of a list or a set, `entries<K: Debug, V: Debug, I>` of a
            // map: each written part is handed its record.
            StdItem::Fmt(FmtFunction::Builder(builder, BuilderMethod::Entries)) => generic_args
                .types()
                .take(if builder == DebugBuilder::Map { 2 } else { 1 })
                .map(|part| self.prove(StdTrait::Fmt(FmtTrait::Debug), part, &[], span))
                .collect(),
            StdItem::Fmt(FmtFunction::Builder(_, _)) => Vec::new(),
            StdItem::Fmt(
                function @ (FmtFunction::DebugStructFinish(_) | FmtFunction::DebugTupleFinish(_)),
            ) => self.format_field_impls(function, id),
            StdItem::String(
                StringFunction::Contains
                | StringFunction::New
                | StringFunction::Deref
                | StringFunction::Trim
                | StringFunction::IsEmpty
                | StringFunction::StartsWith
                | StringFunction::Len
                | StringFunction::ToUppercase
                | StringFunction::StripPrefix
                | StringFunction::Push
                | StringFunction::Chars
                | StringFunction::ToOwned
                | StringFunction::PushStr
                | StringFunction::Insert
                | StringFunction::CharIndices
                | StringFunction::Bytes
                | StringFunction::Get
                | StringFunction::Find
                | StringFunction::Rfind
                | StringFunction::Split
                | StringFunction::SplitWhitespace
                | StringFunction::Lines
                | StringFunction::TrimStart
                | StringFunction::TrimEnd
                | StringFunction::TrimMatches
                | StringFunction::StripSuffix
                | StringFunction::Replace
                | StringFunction::ToLowercase
                | StringFunction::EndsWith
                | StringFunction::Repeat
                | StringFunction::SplitOnce
                | StringFunction::AsBytes
                | StringFunction::ToAsciiUppercase
                | StringFunction::ToAsciiLowercase
                | StringFunction::EqIgnoreAsciiCase
                | StringFunction::Index
                | StringFunction::Truncate
                | StringFunction::Clear
                | StringFunction::InsertStr
                | StringFunction::Retain
                | StringFunction::Remove
                | StringFunction::Pop
                | StringFunction::SplitOff
                | StringFunction::Drain
                | StringFunction::TrimStartMatches
                | StringFunction::TrimEndMatches,
            ) => Vec::new(),
            StdItem::String(StringFunction::ToString) => generic_args
                .types()
                .next()
                .map(|value| self.prove(StdTrait::Fmt(FmtTrait::Display), value, &[], span))
                .into_iter()
                .collect(),
            StdItem::String(StringFunction::Parse) => generic_args
                .types()
                .next()
                .map(|parsed| self.prove(StdTrait::FromStr, parsed, &[], span))
                .into_iter()
                .collect(),
            StdItem::Vec(
                VecFunction::New
                | VecFunction::WithCapacity
                | VecFunction::IntoIter
                | VecFunction::BoxIntoVec
                | VecFunction::Push
                | VecFunction::WriteBoxViaMove
                | VecFunction::BoxNewUninit
                | VecFunction::BoxNew
                | VecFunction::Len
                | VecFunction::Iter
                | VecFunction::Pop
                | VecFunction::Clear
                | VecFunction::First
                | VecFunction::IsEmpty
                | VecFunction::ToVec
                | VecFunction::AsSlice,
            ) => Vec::new(),
            StdItem::Vec(
                VecFunction::Insert
                | VecFunction::Remove
                | VecFunction::SwapRemove
                | VecFunction::Retain
                | VecFunction::Truncate
                | VecFunction::Drain
                | VecFunction::Splice
                | VecFunction::Extend
                | VecFunction::SplitOff
                | VecFunction::ResizeWith
                | VecFunction::RetainMut
                | VecFunction::DedupBy,
            ) => Vec::new(),
            StdItem::Vec(VecFunction::ExtendFromSlice | VecFunction::Resize) => generic_args
                .types()
                .next()
                .map(|element| self.prove(StdTrait::Clone, element, &[], span))
                .into_iter()
                .collect(),
            StdItem::Vec(VecFunction::Dedup) => generic_args
                .types()
                .next()
                .map(|element| self.prove(StdTrait::PartialEq, element, &[], span))
                .into_iter()
                .collect(),
            StdItem::Vec(VecFunction::DedupByKey) => generic_args
                .types()
                .last()
                .map(|key| self.prove(StdTrait::PartialEq, key, &[], span))
                .into_iter()
                .collect(),
            StdItem::Vec(VecFunction::FromElem) => generic_args
                .types()
                .next()
                .map(|element| self.prove(StdTrait::Clone, element, &[], span))
                .into_iter()
                .collect(),
            StdItem::Iter(function) => self.iterator_impls(function, generic_args, id, span),
            StdItem::Num(
                NumFunction::Method(..)
                | NumFunction::Ascii(_)
                | NumFunction::From
                | NumFunction::TryFrom
                | NumFunction::TryInto,
            ) => Vec::new(),
            StdItem::Ops(_) => self.call_proofs(def_id, generic_args, span),
            StdItem::Mem(MemFunction::Take) => generic_args
                .types()
                .next()
                .map(|taken| self.prove(StdTrait::Default, taken, &[], span))
                .into_iter()
                .collect(),
            StdItem::Mem(
                MemFunction::Swap
                | MemFunction::Replace
                | MemFunction::Drop
                | MemFunction::Forget
                | MemFunction::ManuallyDrop,
            ) => Vec::new(),
            StdItem::Range(
                RangeFunction::Inclusive
                | RangeFunction::From
                | RangeFunction::To
                | RangeFunction::ToInclusive
                | RangeFunction::Start
                | RangeFunction::End
                | RangeFunction::IntoInner,
            ) => Vec::new(),
            StdItem::Range(RangeFunction::Contains(_) | RangeFunction::IsEmpty(_)) => generic_args
                .types()
                .next()
                .map(|element| self.prove(StdTrait::PartialOrd, element, &[], span))
                .into_iter()
                .collect(),
            StdItem::Panic(
                PanicFunction::Format
                | PanicFunction::Message
                | PanicFunction::Unreachable
                | PanicFunction::Explicit
                | PanicFunction::Exit,
            ) => Vec::new(),
            StdItem::Panic(PanicFunction::Display | PanicFunction::UnreachableDisplay) => {
                generic_args
                    .types()
                    .next()
                    .map(|shown| self.prove(StdTrait::Fmt(FmtTrait::Display), shown, &[], span))
                    .into_iter()
                    .collect()
            }
            StdItem::Panic(PanicFunction::AssertFailed) => generic_args
                .types()
                .take(2)
                .map(|self_ty| self.prove(StdTrait::Fmt(FmtTrait::Debug), self_ty, &[], span))
                .collect(),
            StdItem::Slice(
                SliceFunction::Len
                | SliceFunction::SplitAtMut
                | SliceFunction::SplitAt
                | SliceFunction::IterMut
                | SliceFunction::SortBy
                | SliceFunction::SortUnstableBy
                | SliceFunction::BinarySearchBy
                | SliceFunction::RotateLeft
                | SliceFunction::Windows
                | SliceFunction::Chunks
                | SliceFunction::Reverse
                | SliceFunction::Swap
                | SliceFunction::Last
                | SliceFunction::FirstMut
                | SliceFunction::LastMut
                | SliceFunction::SplitFirstMut
                | SliceFunction::SplitLastMut
                | SliceFunction::Get
                | SliceFunction::GetMut,
            ) => Vec::new(),
            StdItem::Slice(
                SliceFunction::Fill | SliceFunction::Repeat | SliceFunction::CloneFromSlice,
            ) => generic_args
                .types()
                .next()
                .map(|element| self.prove(StdTrait::Clone, element, &[], span))
                .into_iter()
                .collect(),
            StdItem::Slice(
                SliceFunction::Sort | SliceFunction::SortUnstable | SliceFunction::BinarySearch,
            ) => generic_args
                .types()
                .next()
                .map(|element| self.prove(StdTrait::Ord, element, &[], span))
                .into_iter()
                .collect(),
            StdItem::Slice(
                SliceFunction::SortByKey
                | SliceFunction::SortUnstableByKey
                | SliceFunction::BinarySearchByKey,
            ) => generic_args
                .types()
                .nth(1)
                .map(|key| self.prove(StdTrait::Ord, key, &[], span))
                .into_iter()
                .collect(),
            StdItem::Slice(
                SliceFunction::Contains | SliceFunction::StartsWith | SliceFunction::EndsWith,
            ) => generic_args
                .types()
                .next()
                .map(|element| self.prove(StdTrait::PartialEq, element, &[], span))
                .into_iter()
                .collect(),
            StdItem::Slice(SliceFunction::Concat | SliceFunction::Join) => self
                .container_element(self.thir[id].ty)
                .map(|element| self.prove(StdTrait::Clone, element, &[], span))
                .into_iter()
                .collect(),
            StdItem::OptionResult(
                OptionResultFunction::BoolThenSome
                | OptionResultFunction::BoolThen
                | OptionResultFunction::OptionUnwrap
                | OptionResultFunction::OptionExpect
                | OptionResultFunction::OptionIsSome
                | OptionResultFunction::OptionIsNone
                | OptionResultFunction::OptionMap
                | OptionResultFunction::OptionAndThen
                | OptionResultFunction::OptionOrElse
                | OptionResultFunction::OptionOr
                | OptionResultFunction::OptionFilter
                | OptionResultFunction::OptionUnwrapOr
                | OptionResultFunction::OptionUnwrapOrElse
                | OptionResultFunction::OptionOkOr
                | OptionResultFunction::OptionOkOrElse
                | OptionResultFunction::OptionTake
                | OptionResultFunction::OptionReplace
                | OptionResultFunction::OptionAsRef
                | OptionResultFunction::OptionAsMut
                | OptionResultFunction::OptionGetOrInsertWith
                | OptionResultFunction::OptionZip
                | OptionResultFunction::OptionXor
                | OptionResultFunction::OptionFlatten
                | OptionResultFunction::OptionIsSomeAnd
                | OptionResultFunction::OptionIsNoneOr
                | OptionResultFunction::OptionMapOr
                | OptionResultFunction::OptionMapOrElse
                | OptionResultFunction::OptionCopied
                | OptionResultFunction::OptionIter
                | OptionResultFunction::OptionInsert
                | OptionResultFunction::OptionGetOrInsert
                | OptionResultFunction::OptionIterMut
                | OptionResultFunction::OptionTakeIf
                | OptionResultFunction::OptionUnzip
                | OptionResultFunction::ResultIterMut
                | OptionResultFunction::ResultIsOk
                | OptionResultFunction::ResultMapErr
                | OptionResultFunction::ResultMap
                | OptionResultFunction::ResultAndThen
                | OptionResultFunction::ResultUnwrapOr
                | OptionResultFunction::ResultOrElse
                | OptionResultFunction::ResultOk
                | OptionResultFunction::ResultErr
                | OptionResultFunction::ResultAsMut
                | OptionResultFunction::ResultIsErr,
            ) => Vec::new(),
            StdItem::OptionResult(
                OptionResultFunction::OptionUnwrapOrDefault
                | OptionResultFunction::ResultUnwrapOrDefault
                | OptionResultFunction::OptionGetOrInsertDefault,
            ) => generic_args
                .types()
                .next()
                .map(|output| self.prove(StdTrait::Default, output, &[], span))
                .into_iter()
                .collect(),
            StdItem::OptionResult(
                OptionResultFunction::OptionAsDeref | OptionResultFunction::OptionAsDerefMut,
            ) => {
                if !generic_args
                    .types()
                    .next()
                    .is_some_and(|ty| deref_is_erased(self, ty))
                {
                    self.resolver.error(
                        span,
                        "rydshift: this Option dereference cannot be represented exactly",
                    );
                }
                Vec::new()
            }
            StdItem::OptionResult(
                OptionResultFunction::ResultUnwrap | OptionResultFunction::ResultExpect,
            ) => generic_args
                .types()
                .nth(1)
                .map(|error| self.prove(StdTrait::Fmt(FmtTrait::Debug), error, &[], span))
                .into_iter()
                .collect(),
            StdItem::OptionResult(
                OptionResultFunction::ResultUnwrapErr | OptionResultFunction::ResultExpectErr,
            ) => generic_args
                .types()
                .next()
                .map(|ok| self.prove(StdTrait::Fmt(FmtTrait::Debug), ok, &[], span))
                .into_iter()
                .collect(),
            StdItem::OptionResult(
                OptionResultFunction::OptionCloned | OptionResultFunction::ResultCloned,
            ) => self
                .container_element(self.thir[id].ty)
                .map(|self_ty| self.prove(StdTrait::Clone, self_ty, &[], span))
                .into_iter()
                .collect(),
        }
    }
}
