//! The standard library's functions that the resolver has nothing to decide about, each the
//! runtime's: a static or a method of one of its types.

use rydshift_ir::call::{Call, Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::cell::CellFunction;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use self::choices::Chooser;
use super::strings::searched::Searched;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::changed_in_place;

mod choices;
mod owned;

/// How a function of the runtime is called: a static of one of its types, or a method of what it
/// is called on, its first argument.
#[derive(Clone, Copy)]
pub(super) enum Called {
    Made(Runtime, &'static str),
    Method(&'static str),
}

/// Whether a function of the runtime may panic, and is called with `try`.
#[derive(Clone, Copy)]
pub(super) enum Panics {
    May,
    Never,
}

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn library_call(
        &mut self,
        function: LibraryFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (called, panics) = match function {
            // `thread::panicking`: whether a destructor a panic unwinds through runs.
            LibraryFunction::ThreadPanicking => {
                return Some(Runtime::Panics.value().member("panicking"));
            }
            LibraryFunction::DefaultHasherNew => {
                return Some(Runtime::DefaultHasher.value().call(Vec::new()));
            }
            // What searches text by a pattern is made of the searcher its pattern is.
            LibraryFunction::StrRsplit => {
                return self.text_search(Searched::Rsplit, arguments, span, out);
            }
            LibraryFunction::StrSplitn => {
                return self.text_search(Searched::Splitn, arguments, span, out);
            }
            LibraryFunction::StrRsplitn => {
                return self.text_search(Searched::Rsplitn, arguments, span, out);
            }
            LibraryFunction::StrSplitTerminator => {
                return self.text_search(Searched::SplitTerminator, arguments, span, out);
            }
            LibraryFunction::StrRsplitTerminator => {
                return self.text_search(Searched::RsplitTerminator, arguments, span, out);
            }
            LibraryFunction::StrSplitInclusive => {
                return self.text_search(Searched::SplitInclusive, arguments, span, out);
            }
            LibraryFunction::StrMatches => {
                return self.text_search(Searched::Matches, arguments, span, out);
            }
            LibraryFunction::StrRmatches => {
                return self.text_search(Searched::Rmatches, arguments, span, out);
            }
            LibraryFunction::StrMatchIndices => {
                return self.text_search(Searched::MatchIndices, arguments, span, out);
            }
            LibraryFunction::StrRmatchIndices => {
                return self.text_search(Searched::RmatchIndices, arguments, span, out);
            }
            LibraryFunction::StrRsplitOnce => {
                return self.text_search(Searched::RsplitOnce, arguments, span, out);
            }
            LibraryFunction::StrReplacen => {
                return self.text_search(Searched::Replacen, arguments, span, out);
            }
            // A borrow of what a result holds is what it holds, and a copy of a shared one Swift's
            // own.
            LibraryFunction::ResultAsRef => return self.one(arguments, span, out),
            LibraryFunction::ResultCopied => {
                let shared = matches!(
                    arguments.first().map(|result| &result.ty),
                    Some(Type::Std(StdType::Result, parts))
                        if matches!(parts.first(), Some(Type::Reference { mutable: false, .. }))
                );
                if !shared {
                    return self
                        .module
                        .unsupported(Some(span), "`copied` of a result of this type");
                }
                return self.one(arguments, span, out);
            }
            LibraryFunction::ArrayFromFn => {
                return self.array_from_fn(arguments, output, span, out);
            }
            // Each element mapped in order, by Swift's own `map`; what a panic leaves is dropped
            // by Rust's guard, which no element here has glue for.
            LibraryFunction::ArrayMap => {
                let (
                    Some(Type::Array { element, .. }),
                    Type::Array {
                        element: mapped, ..
                    },
                ) = (arguments.first().map(|array| &array.ty), output)
                else {
                    return self
                        .module
                        .unsupported(Some(span), "`map` of an array of this type");
                };
                if self.module.has_glue(element, span)? || self.module.has_glue(mapped, span)? {
                    return self.module.unsupported(
                        Some(span),
                        "`map` of an array whose elements have a destructor",
                    );
                }
                (Called::Method("map"), Panics::May)
            }
            LibraryFunction::ResultIter => {
                let result = arguments.first()?;
                let value = self.one(arguments, span, out)?;
                return self.result_items(value, &result.ty, call, span);
            }
            // A `Cow` of `str` is the `String` it owns or made of what it borrowed, which
            // `into_owned` gives and a `&mut` of which `to_mut` is.
            LibraryFunction::CowIntoOwned | LibraryFunction::CowToMut
                if arguments.first().is_some_and(|cow| {
                    matches!(cow.ty.peel_references(), Type::Std(StdType::String, _))
                }) =>
            {
                return self.one(arguments, span, out);
            }
            // `into_owned` and `to_mut` of a `Cow`, handed the `ToOwned` of what it borrows; a
            // `&mut` of an object of the runtime's that `to_mut` gives is the object.
            LibraryFunction::CowIntoOwned => {
                let (_, owned) = self.cow_parts(arguments, span)?;
                let handed = self.owning_handed(call, owned, span)?;
                let cow = self.one(arguments, span, out)?;
                return Some(cow.member("intoOwned").call(handed).tried());
            }
            LibraryFunction::CowToMut => {
                let (cow_type, owned) = self.cow_parts(arguments, span)?;
                let mut handed = vec![self.one(arguments, span, out)?];
                handed.extend(self.owning_handed(call, owned, span)?);
                let method = if changed_in_place(owned) {
                    "toMutObject"
                } else {
                    "toMut"
                };
                return Some(
                    SwiftExpression::TypeName(self.ty(cow_type, span)?)
                        .member(method)
                        .call(handed)
                        .tried(),
                );
            }
            // A borrow of what a bound holds is what it holds.
            LibraryFunction::BoundAsRef => return self.one(arguments, span, out),
            LibraryFunction::BoundMap => (Called::Method("map"), Panics::May),
            LibraryFunction::BoundCloned => {
                let Some(proof) = proved(call, StdTrait::Clone) else {
                    self.module
                        .error(span, "rydshift: `cloned` without the `Clone` it clones by");
                    return None;
                };
                let witness = self.module.witness_type(proof, span)?;
                let bound = self.one(arguments, span, out)?;
                return Some(
                    bound
                        .member("cloned")
                        .call(vec![SwiftExpression::Metatype(witness)])
                        .tried(),
                );
            }
            LibraryFunction::OptionTranspose | LibraryFunction::ResultTranspose => {
                (Called::Method("transpose"), Panics::Never)
            }
            LibraryFunction::StrIsCharBoundary => (Called::Method("isCharBoundary"), Panics::Never),
            LibraryFunction::StrIsAscii => (Called::Method("isAscii"), Panics::Never),
            LibraryFunction::StrSplitAt => (Called::Method("splitAt"), Panics::May),
            LibraryFunction::StrSplitAtChecked => (Called::Method("splitAtChecked"), Panics::Never),
            LibraryFunction::StrTrimLeft => (Called::Method("trimStart"), Panics::Never),
            LibraryFunction::StrTrimRight => (Called::Method("trimEnd"), Panics::Never),
            LibraryFunction::StringWithCapacity => (
                Called::Made(Runtime::RustString, "withCapacity"),
                Panics::May,
            ),
            LibraryFunction::StringAsBytes | LibraryFunction::FromUtf8ErrorAsBytes => {
                (Called::Method("asBytes"), Panics::Never)
            }
            LibraryFunction::StringFromUtf8 => {
                (Called::Made(Runtime::RustString, "fromUtf8"), Panics::Never)
            }
            LibraryFunction::StrFromUtf8 => (Called::Made(Runtime::Str, "fromUtf8"), Panics::Never),
            LibraryFunction::Utf8ErrorValidUpTo => (Called::Method("validUpTo"), Panics::Never),
            LibraryFunction::Utf8ErrorErrorLen => (Called::Method("errorLen"), Panics::Never),
            LibraryFunction::FromUtf8ErrorUtf8Error => (Called::Method("utf8Error"), Panics::Never),
            LibraryFunction::StringIntoBytes | LibraryFunction::FromUtf8ErrorIntoBytes => {
                (Called::Method("intoBytes"), Panics::Never)
            }
            LibraryFunction::CharFromU32 => (Called::Made(Runtime::Char, "fromU32"), Panics::Never),
            LibraryFunction::CharLenUtf16 => {
                (Called::Made(Runtime::Char, "lenUtf16"), Panics::Never)
            }
            LibraryFunction::CharIsDigit => (Called::Made(Runtime::Char, "isDigit"), Panics::May),
            LibraryFunction::CharIsControl => {
                (Called::Made(Runtime::Char, "isControl"), Panics::Never)
            }
            LibraryFunction::CharIsAscii => (Called::Made(Runtime::Char, "isAscii"), Panics::Never),
            LibraryFunction::CharIsAsciiAlphanumeric => (
                Called::Made(Runtime::Char, "isAsciiAlphanumeric"),
                Panics::Never,
            ),
            LibraryFunction::CharIsAsciiOctdigit => (
                Called::Made(Runtime::Char, "isAsciiOctdigit"),
                Panics::Never,
            ),
            LibraryFunction::CharIsAsciiHexdigit => (
                Called::Made(Runtime::Char, "isAsciiHexdigit"),
                Panics::Never,
            ),
            LibraryFunction::CharIsAsciiGraphic => {
                (Called::Made(Runtime::Char, "isAsciiGraphic"), Panics::Never)
            }
            LibraryFunction::CharIsAsciiWhitespace => (
                Called::Made(Runtime::Char, "isAsciiWhitespace"),
                Panics::Never,
            ),
            LibraryFunction::CharIsAsciiControl => {
                (Called::Made(Runtime::Char, "isAsciiControl"), Panics::Never)
            }
            LibraryFunction::CharToAsciiUppercase => (
                Called::Made(Runtime::Char, "toAsciiUppercase"),
                Panics::Never,
            ),
            LibraryFunction::CharToAsciiLowercase => (
                Called::Made(Runtime::Char, "toAsciiLowercase"),
                Panics::Never,
            ),
            LibraryFunction::ArcNew => {
                return self.cell_call(CellFunction::RcNew, call, arguments, output, span, out);
            }
            LibraryFunction::ArcStrongCount => {
                (Called::Made(Runtime::Rc, "strongCount"), Panics::Never)
            }
            LibraryFunction::ArcWeakCount => {
                (Called::Made(Runtime::Rc, "weakCount"), Panics::Never)
            }
            LibraryFunction::ArcDowngrade => {
                (Called::Made(Runtime::Rc, "downgrade"), Panics::Never)
            }
            LibraryFunction::ArcPtrEq => (Called::Made(Runtime::Rc, "ptrEq"), Panics::Never),
            LibraryFunction::WeakUpgrade => (Called::Made(Runtime::Weak, "upgrade"), Panics::Never),
            LibraryFunction::MutexNew | LibraryFunction::RwLockNew => {
                let values = self.operands(arguments.iter(), out)?;
                return Some(SwiftExpression::TypeName(self.ty(output, span)?).call(values));
            }
            LibraryFunction::MutexLock => (Called::Method("lock"), Panics::May),
            LibraryFunction::MutexTryLock => (Called::Method("tryLock"), Panics::Never),
            LibraryFunction::MutexIsPoisoned => {
                return Some(self.one(arguments, span, out)?.member("isPoisoned"));
            }
            // A size of zero panics.
            LibraryFunction::SliceChunksMut => (Called::Method("chunksMut"), Panics::May),
            LibraryFunction::MutexIntoInner | LibraryFunction::PoisonErrorIntoInner => {
                (Called::Method("intoInner"), Panics::Never)
            }
            LibraryFunction::RwLockRead => (Called::Method("read"), Panics::May),
            LibraryFunction::RwLockWrite => (Called::Method("write"), Panics::May),
            LibraryFunction::PoisonErrorGetRef => (Called::Method("getRef"), Panics::Never),
            // As `Option`'s: its location is handed to nothing.
            LibraryFunction::ResultUnwrapOrElse => {
                self.caller_consumed = true;
                (Called::Method("unwrapOrElse"), Panics::May)
            }
            LibraryFunction::CellReplace => (Called::Method("replace"), Panics::Never),
            LibraryFunction::CellIntoInner => (Called::Method("intoInner"), Panics::Never),
            LibraryFunction::CellSwap => (Called::Method("swap"), Panics::Never),
            LibraryFunction::RefClone => (Called::Made(Runtime::Ref, "clone"), Panics::Never),
            LibraryFunction::RefMap => (Called::Made(Runtime::Ref, "map"), Panics::May),
            LibraryFunction::CmpMaxBy => {
                return self.chosen_by(Chooser::MaxBy, call, arguments, span, out);
            }
            LibraryFunction::CmpMinBy => {
                return self.chosen_by(Chooser::MinBy, call, arguments, span, out);
            }
            LibraryFunction::CmpMaxByKey => {
                return self.chosen_by(Chooser::MaxByKey, call, arguments, span, out);
            }
            LibraryFunction::CmpMinByKey => {
                return self.chosen_by(Chooser::MinByKey, call, arguments, span, out);
            }
            LibraryFunction::StringFromUtf8Lossy => (
                Called::Made(Runtime::RustString, "fromUtf8Lossy"),
                Panics::Never,
            ),
            LibraryFunction::StrEscapeDebug => (Called::Method("escapeDebug"), Panics::Never),
            // A size of zero panics.
            LibraryFunction::SliceChunksExact => {
                let Some(Type::Slice(element)) =
                    arguments.first().map(|slice| slice.ty.peel_references())
                else {
                    return self
                        .module
                        .unsupported(Some(span), "`chunks_exact` of this type");
                };
                let slices = Runtime::Slices.ty(vec![self.ty(element, span)?]);
                let values = self.operands(arguments.iter(), out)?;
                return Some(
                    SwiftExpression::TypeName(slices)
                        .member("chunksExact")
                        .call(values)
                        .tried(),
                );
            }
            LibraryFunction::DurationNew => {
                (Called::Made(Runtime::RustDuration, "new"), Panics::May)
            }
            LibraryFunction::DurationFromMicros => (
                Called::Made(Runtime::RustDuration, "fromMicros"),
                Panics::Never,
            ),
            LibraryFunction::DurationFromNanos => (
                Called::Made(Runtime::RustDuration, "fromNanos"),
                Panics::Never,
            ),
            LibraryFunction::DurationFromSecsF64 => (
                Called::Made(Runtime::RustDuration, "fromSecsF64"),
                Panics::May,
            ),
            LibraryFunction::DurationFromSecsF32 => (
                Called::Made(Runtime::RustDuration, "fromSecsF32"),
                Panics::May,
            ),
            LibraryFunction::DurationTryFromSecsF64 => (
                Called::Made(Runtime::RustDuration, "tryFromSecsF64"),
                Panics::Never,
            ),
            LibraryFunction::DurationTryFromSecsF32 => (
                Called::Made(Runtime::RustDuration, "tryFromSecsF32"),
                Panics::Never,
            ),
            LibraryFunction::InstantNow => (Called::Made(Runtime::Instant, "now"), Panics::May),
            LibraryFunction::SystemTimeNow => {
                (Called::Made(Runtime::SystemTime, "now"), Panics::May)
            }
            LibraryFunction::DurationIsZero => (Called::Method("isZero"), Panics::Never),
            LibraryFunction::DurationSubsecMicros => {
                (Called::Method("subsecMicros"), Panics::Never)
            }
            LibraryFunction::DurationSubsecNanos => (Called::Method("subsecNanos"), Panics::Never),
            LibraryFunction::DurationAsMicros => (Called::Method("asMicros"), Panics::Never),
            LibraryFunction::DurationAsNanos => (Called::Method("asNanos"), Panics::Never),
            LibraryFunction::DurationAsSecsF64 => (Called::Method("asSecsF64"), Panics::Never),
            LibraryFunction::DurationAsSecsF32 => (Called::Method("asSecsF32"), Panics::Never),
            LibraryFunction::DurationAbsDiff => (Called::Method("absDiff"), Panics::Never),
            LibraryFunction::DurationCheckedAdd => (Called::Method("checkedAdd"), Panics::Never),
            LibraryFunction::DurationCheckedSub => (Called::Method("checkedSub"), Panics::Never),
            LibraryFunction::DurationCheckedMul => (Called::Method("checkedMul"), Panics::Never),
            LibraryFunction::DurationCheckedDiv => (Called::Method("checkedDiv"), Panics::Never),
            LibraryFunction::DurationSaturatingAdd => {
                (Called::Method("saturatingAdd"), Panics::Never)
            }
            LibraryFunction::DurationSaturatingSub => {
                (Called::Method("saturatingSub"), Panics::Never)
            }
            LibraryFunction::DurationSaturatingMul => {
                (Called::Method("saturatingMul"), Panics::Never)
            }
            LibraryFunction::DurationMulF64 => (Called::Method("mulF64"), Panics::May),
            LibraryFunction::DurationDivF64 => (Called::Method("divF64"), Panics::May),
            LibraryFunction::DurationDivDurationF64 => {
                (Called::Method("divDurationF64"), Panics::Never)
            }
            LibraryFunction::InstantElapsed => (Called::Method("elapsed"), Panics::May),
            LibraryFunction::InstantDurationSince => {
                (Called::Method("durationSince"), Panics::Never)
            }
            LibraryFunction::InstantCheckedDurationSince => {
                (Called::Method("checkedDurationSince"), Panics::Never)
            }
            LibraryFunction::InstantSaturatingDurationSince => {
                (Called::Method("saturatingDurationSince"), Panics::Never)
            }
            LibraryFunction::InstantCheckedAdd => (Called::Method("checkedAdd"), Panics::Never),
            LibraryFunction::InstantCheckedSub => (Called::Method("checkedSub"), Panics::Never),
            LibraryFunction::SystemTimeDurationSince => {
                (Called::Method("durationSince"), Panics::Never)
            }
            LibraryFunction::SystemTimeElapsed => (Called::Method("elapsed"), Panics::May),
            LibraryFunction::SystemTimeCheckedAdd => (Called::Method("checkedAdd"), Panics::Never),
            LibraryFunction::SystemTimeCheckedSub => (Called::Method("checkedSub"), Panics::Never),
            LibraryFunction::SystemTimeErrorDuration => (Called::Method("duration"), Panics::Never),
            LibraryFunction::RcTryUnwrap
            | LibraryFunction::ArcTryUnwrap
            | LibraryFunction::WeakNew
            | LibraryFunction::WeakStrongCount
            | LibraryFunction::WeakWeakCount
            | LibraryFunction::RefCellTryBorrow
            | LibraryFunction::RefCellTryBorrowMut
            | LibraryFunction::RefCellSwap
            | LibraryFunction::OptionUnwrapUnchecked
            | LibraryFunction::OptionInspect
            | LibraryFunction::OptionAnd
            | LibraryFunction::ResultIsOkAnd
            | LibraryFunction::ResultIsErrAnd
            | LibraryFunction::ResultMapOr
            | LibraryFunction::ResultMapOrElse
            | LibraryFunction::ResultInspect
            | LibraryFunction::ResultInspectErr
            | LibraryFunction::ResultAnd
            | LibraryFunction::ResultOr
            | LibraryFunction::ResultUnwrapUnchecked
            | LibraryFunction::ResultUnwrapErrUnchecked
            | LibraryFunction::ResultFlatten
            | LibraryFunction::StrSplitAsciiWhitespace
            | LibraryFunction::StrTrimAscii
            | LibraryFunction::StrTrimAsciiStart
            | LibraryFunction::StrTrimAsciiEnd
            | LibraryFunction::StrStripCircumfix
            | LibraryFunction::StrTrimPrefix
            | LibraryFunction::StrTrimSuffix
            | LibraryFunction::StrFloorCharBoundary
            | LibraryFunction::StrCeilCharBoundary
            | LibraryFunction::CharEscapeDebug
            | LibraryFunction::RandomStateNew
            | LibraryFunction::BuildHasherDefaultNew
            | LibraryFunction::SliceCopyFromSlice
            | LibraryFunction::VecFrom
            | LibraryFunction::ArrayLen
            | LibraryFunction::VecAppend
            | LibraryFunction::VecFirst
            | LibraryFunction::VecLast
            | LibraryFunction::SliceFillWith
            | LibraryFunction::SliceRotateRight
            | LibraryFunction::SliceSplitFirst
            | LibraryFunction::SliceSplitLast => {
                return self.module.unsupported(
                    Some(span),
                    &format!("the standard library's `{function:?}`"),
                );
            }
        };
        self.runtime_call(called, panics, arguments, span, out)
    }

    pub(super) fn runtime_call(
        &mut self,
        called: Called,
        panics: Panics,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let call = match called {
            Called::Made(runtime, name) => runtime.value().member(name).call(values.collect()),
            Called::Method(name) => {
                let Some(receiver) = values.next() else {
                    self.module.error(
                        span,
                        "rydshift: a method of the runtime's without its receiver",
                    );
                    return None;
                };
                receiver.member(name).call(values.collect())
            }
        };
        Some(match panics {
            Panics::May => call.tried(),
            Panics::Never => call,
        })
    }
}

/// The proof of `bound` among those `call` is handed.
fn proved(call: &Call, bound: StdTrait) -> Option<&Proof> {
    call.proofs
        .iter()
        .find(|proof| proof.trait_ref.trait_id == TraitId::Std(bound))
}
