//! Trait implementations selected by standard-library calls.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, TypeVisitableExt};
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::any::AnyFunction;
use rydshift_ir::std_item::char::CharFunction;
use rydshift_ir::std_item::clone::CloneFunction;
use rydshift_ir::std_item::cmp::CmpFunction;
use rydshift_ir::std_item::fmt::{BuilderMethod, DebugBuilder, FmtFunction, FmtTrait};
use rydshift_ir::std_item::future::FutureFunction;
use rydshift_ir::std_item::hint::HintFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::std_item::num::NumFunction;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::std_item::panic::PanicFunction;
use rydshift_ir::std_item::range::RangeFunction;
use rydshift_ir::std_item::string::StringFunction;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::types::Type;
use rydshift_ir::types::tried::{Family, family};

use super::super::body::BodyResolver;
use super::site::CallSite;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The impls a std item's bounds select at this call.
    pub(super) fn std_impls(
        &mut self,
        item: StdItem,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        site: &CallSite<'tcx>,
    ) -> Vec<Proof> {
        let span = site.span;
        match item {
            // A slice's runs hold the predicate they are handed, as a value.
            StdItem::Layout(_) | StdItem::SliceRuns(_) => Vec::new(),
            // A cell's closures are values it is handed, and its records the program's.
            StdItem::Once(_) => Vec::new(),
            // What a type's identity is read of: `TypeId::of`'s and a downcast's type argument,
            // the last of `Box::downcast`'s, after its allocator.
            StdItem::Any(function) => match function {
                AnyFunction::BoxDowncast => generic_args.types().last(),
                AnyFunction::TypeOf
                | AnyFunction::Is
                | AnyFunction::DowncastRef
                | AnyFunction::DowncastMut => generic_args.types().next(),
            }
            .map(|named| self.prove(StdTrait::Any, named, &[], span))
            .into_iter()
            .collect(),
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
                | FutureFunction::PinAsRef
                | FutureFunction::ThreadYield
                | FutureFunction::Ready
                | FutureFunction::PollIsReady
                | FutureFunction::PollIsPending
                | FutureFunction::PollMap
                | FutureFunction::PollMapOk
                | FutureFunction::PollMapErr,
            ) => Vec::new(),
            StdItem::Collection(function) => self.collection_impls(function, site.output, span),
            StdItem::CollectionMethod(call) => {
                self.collection_method_impls(call, generic_args, site, span)
            }
            StdItem::Duration(_) | StdItem::Net(_) => Vec::new(),
            // A path, environment or file system function's bound views what it is handed.
            StdItem::Io(_) | StdItem::Path(_) | StdItem::Env(_) | StdItem::Fs(_) => {
                self.call_proofs(def_id, generic_args, span)
            }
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
                vec![self.prove(StdTrait::Default, site.output, &[], span)]
            }
            // An ordered choice calls the type's own method by `Ord`, and compares by
            // `PartialOrd` otherwise.
            StdItem::Cmp(
                CmpFunction::Max
                | CmpFunction::Min
                | CmpFunction::MinMethod
                | CmpFunction::MaxMethod
                | CmpFunction::Clamp,
            ) => {
                let mut proofs = self.call_proofs(def_id, generic_args, span);
                proofs.extend(
                    generic_args
                        .types()
                        .next()
                        .map(|value| self.prove(StdTrait::PartialOrd, value, &[], span)),
                );
                proofs
            }
            StdItem::Cmp(
                CmpFunction::PartialLt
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
            StdItem::Hint(HintFunction::BlackBox | HintFunction::SpinLoop) => Vec::new(),
            StdItem::Library(function) => self.library_impls(function, generic_args, span),
            // `Argument::new_debug<T: Debug>(&T)`: the bound is on `T`, which a
            // coercion to a trait object can hide behind the argument type.
            StdItem::Fmt(FmtFunction::ArgumentNew(_)) => {
                self.argument_new_proofs(def_id, generic_args, site, span)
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
            ) => self.format_field_impls(function, site),
            StdItem::String(
                StringFunction::Contains
                | StringFunction::New
                | StringFunction::Deref
                | StringFunction::Trim
                | StringFunction::IsEmpty
                | StringFunction::StartsWith
                | StringFunction::Len
                | StringFunction::Capacity
                | StringFunction::Reserve
                | StringFunction::TryReserve
                | StringFunction::TryReserveExact
                | StringFunction::ReserveExact
                | StringFunction::ShrinkToFit
                | StringFunction::ShrinkTo
                | StringFunction::ToUppercase
                | StringFunction::StripPrefix
                | StringFunction::Push
                | StringFunction::Chars
                | StringFunction::PushStr
                | StringFunction::Insert
                | StringFunction::CharIndices
                | StringFunction::Bytes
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
                | StringFunction::MakeAsciiUppercase
                | StringFunction::MakeAsciiLowercase
                | StringFunction::EqIgnoreAsciiCase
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
            // Text is indexed by any `SliceIndex<str>`, whose impl generic code is handed.
            StdItem::String(StringFunction::Get | StringFunction::Index) => {
                self.call_proofs(def_id, generic_args, span)
            }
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
                | VecFunction::BoxLeak
                | VecFunction::Len
                | VecFunction::Iter
                | VecFunction::Pop
                | VecFunction::Clear
                | VecFunction::First
                | VecFunction::IsEmpty
                | VecFunction::AsSlice
                | VecFunction::IntoBoxedSlice
                | VecFunction::IntoVec
                | VecFunction::Capacity
                | VecFunction::Reserve
                | VecFunction::ReserveExact
                | VecFunction::TryReserve
                | VecFunction::TryReserveExact
                | VecFunction::ShrinkToFit
                | VecFunction::ShrinkTo,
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
            StdItem::Vec(
                VecFunction::ExtendFromSlice | VecFunction::Resize | VecFunction::ToVec,
            ) => generic_args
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
            StdItem::Iter(function) => self.iterator_impls(function, generic_args, site, span),
            // A `From` named as a value is handed its impl's proof, whose bounds say how a
            // conversion that clones what it borrows clones it.
            StdItem::Num(NumFunction::From) => self.call_proofs(def_id, generic_args, span),
            StdItem::Num(
                NumFunction::Method(..)
                | NumFunction::Ascii(_)
                | NumFunction::TryFrom
                | NumFunction::TryInto
                | NumFunction::NonZero(_),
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
                | MemFunction::ManuallyDrop
                | MemFunction::UnsafeCell
                | MemFunction::MaybeUninitNew
                | MemFunction::MaybeUninitUninit
                | MemFunction::Discriminant
                | MemFunction::FunctionAddressEq,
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
            StdItem::Range(RangeFunction::Contains(_)) => {
                let mut types = generic_args.types();
                let Some(end) = types.next() else {
                    return Vec::new();
                };
                let Some(item) = types.next() else {
                    return vec![self.prove(StdTrait::PartialOrd, end, &[], span)];
                };
                vec![
                    self.prove(StdTrait::PartialOrd, end, &[item], span),
                    self.prove(StdTrait::PartialOrd, item, &[end], span),
                ]
            }
            StdItem::Range(RangeFunction::IsEmpty(_)) => generic_args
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
                | PanicFunction::Exit
                | PanicFunction::Abort,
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
            StdItem::Slice(function) => {
                self.slice_impls(function, def_id, generic_args, site, span)
            }
            StdItem::Thread(function) => self.thread_impls(function, generic_args, span),
            // Their bounds are markers, and the closures they take are called as they are.
            StdItem::Sync(_) | StdItem::Atomic(_) => Vec::new(),
            StdItem::Unwind(function) => self.unwind_impls(function, generic_args, span),
            // In a short-circuiting fold an impl writes its own of they are of the runtime's flow;
            // elsewhere of the impl of `Try`, or of `FromResidual` of the residual, they select.
            StdItem::OptionResult(
                function @ (OptionResultFunction::TryFromOutput
                | OptionResultFunction::TryBranch
                | OptionResultFunction::TryFromResidual),
            ) => {
                let mut types = generic_args.types();
                let Some(tried) = types.next() else {
                    return Vec::new();
                };
                if self.resolver.resolving_short_circuiting_fold() {
                    return Vec::new();
                }
                let residual: Vec<_> = types.collect();
                let (trait_id, arguments) = if function == OptionResultFunction::TryFromResidual {
                    (StdTrait::FromResidual, &residual[..])
                } else {
                    (StdTrait::Try, &[][..])
                };
                // A type the item's own bounds hide the standard library's impls for, which the
                // standard library's family it is of says, is proved by those impls.
                let resolved = self.ty(tried, span);
                let resolved_arguments: Vec<Type> = arguments
                    .iter()
                    .map(|argument| self.ty(*argument, span))
                    .collect();
                // A result made of another's error converts it, by a `From` rustc proves.
                let converted = if let Some(Family::Result(_, error)) = family(&resolved)
                    && let Some(Some(Family::Result(_, source))) =
                        resolved_arguments.first().map(family)
                {
                    error != source
                } else {
                    false
                };
                if family(&resolved).is_some() && !converted && tried.has_aliases() {
                    return vec![Proof::standard(
                        TraitRef {
                            trait_id: TraitId::Std(trait_id),
                            self_ty: resolved,
                            arguments: resolved_arguments,
                        },
                        Vec::new(),
                    )];
                }
                vec![self.prove(trait_id, tried, arguments, span)]
            }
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
                | OptionResultFunction::OptionIntoIter
                | OptionResultFunction::ResultIntoIter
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
                function @ (OptionResultFunction::OptionAsDeref
                | OptionResultFunction::OptionAsDerefMut),
            ) => self.option_deref_proofs(function, generic_args, span),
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
                .container_element(site.output)
                .map(|self_ty| self.prove(StdTrait::Clone, self_ty, &[], span))
                .into_iter()
                .collect(),
        }
    }
}
