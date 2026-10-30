//! The standard library's functions that the resolver has nothing to decide about, each the
//! runtime's: those of time a static or a method of its type.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::symbol::SpanId;

use super::time::{Panics, Timed};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn library_call(
        &mut self,
        function: LibraryFunction,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (timed, panics) = match function {
            LibraryFunction::DefaultHasherNew => {
                return Some(Runtime::DefaultHasher.value().call(Vec::new()));
            }
            LibraryFunction::DurationNew => {
                (Timed::Made(Runtime::RustDuration, "new"), Panics::May)
            }
            LibraryFunction::DurationFromMicros => (
                Timed::Made(Runtime::RustDuration, "fromMicros"),
                Panics::Never,
            ),
            LibraryFunction::DurationFromNanos => (
                Timed::Made(Runtime::RustDuration, "fromNanos"),
                Panics::Never,
            ),
            LibraryFunction::DurationFromSecsF64 => (
                Timed::Made(Runtime::RustDuration, "fromSecsF64"),
                Panics::May,
            ),
            LibraryFunction::DurationFromSecsF32 => (
                Timed::Made(Runtime::RustDuration, "fromSecsF32"),
                Panics::May,
            ),
            LibraryFunction::DurationTryFromSecsF64 => (
                Timed::Made(Runtime::RustDuration, "tryFromSecsF64"),
                Panics::Never,
            ),
            LibraryFunction::DurationTryFromSecsF32 => (
                Timed::Made(Runtime::RustDuration, "tryFromSecsF32"),
                Panics::Never,
            ),
            LibraryFunction::InstantNow => (Timed::Made(Runtime::Instant, "now"), Panics::May),
            LibraryFunction::SystemTimeNow => {
                (Timed::Made(Runtime::SystemTime, "now"), Panics::May)
            }
            LibraryFunction::DurationIsZero => (Timed::Method("isZero"), Panics::Never),
            LibraryFunction::DurationSubsecMicros => (Timed::Method("subsecMicros"), Panics::Never),
            LibraryFunction::DurationSubsecNanos => (Timed::Method("subsecNanos"), Panics::Never),
            LibraryFunction::DurationAsMicros => (Timed::Method("asMicros"), Panics::Never),
            LibraryFunction::DurationAsNanos => (Timed::Method("asNanos"), Panics::Never),
            LibraryFunction::DurationAsSecsF64 => (Timed::Method("asSecsF64"), Panics::Never),
            LibraryFunction::DurationAsSecsF32 => (Timed::Method("asSecsF32"), Panics::Never),
            LibraryFunction::DurationAbsDiff => (Timed::Method("absDiff"), Panics::Never),
            LibraryFunction::DurationCheckedAdd => (Timed::Method("checkedAdd"), Panics::Never),
            LibraryFunction::DurationCheckedSub => (Timed::Method("checkedSub"), Panics::Never),
            LibraryFunction::DurationCheckedMul => (Timed::Method("checkedMul"), Panics::Never),
            LibraryFunction::DurationCheckedDiv => (Timed::Method("checkedDiv"), Panics::Never),
            LibraryFunction::DurationSaturatingAdd => {
                (Timed::Method("saturatingAdd"), Panics::Never)
            }
            LibraryFunction::DurationSaturatingSub => {
                (Timed::Method("saturatingSub"), Panics::Never)
            }
            LibraryFunction::DurationSaturatingMul => {
                (Timed::Method("saturatingMul"), Panics::Never)
            }
            LibraryFunction::DurationMulF64 => (Timed::Method("mulF64"), Panics::May),
            LibraryFunction::DurationDivF64 => (Timed::Method("divF64"), Panics::May),
            LibraryFunction::DurationDivDurationF64 => {
                (Timed::Method("divDurationF64"), Panics::Never)
            }
            LibraryFunction::InstantElapsed => (Timed::Method("elapsed"), Panics::May),
            LibraryFunction::InstantDurationSince => {
                (Timed::Method("durationSince"), Panics::Never)
            }
            LibraryFunction::InstantCheckedDurationSince => {
                (Timed::Method("checkedDurationSince"), Panics::Never)
            }
            LibraryFunction::InstantSaturatingDurationSince => {
                (Timed::Method("saturatingDurationSince"), Panics::Never)
            }
            LibraryFunction::InstantCheckedAdd => (Timed::Method("checkedAdd"), Panics::Never),
            LibraryFunction::InstantCheckedSub => (Timed::Method("checkedSub"), Panics::Never),
            LibraryFunction::SystemTimeDurationSince => {
                (Timed::Method("durationSince"), Panics::Never)
            }
            LibraryFunction::SystemTimeElapsed => (Timed::Method("elapsed"), Panics::May),
            LibraryFunction::SystemTimeCheckedAdd => (Timed::Method("checkedAdd"), Panics::Never),
            LibraryFunction::SystemTimeCheckedSub => (Timed::Method("checkedSub"), Panics::Never),
            LibraryFunction::SystemTimeErrorDuration => (Timed::Method("duration"), Panics::Never),
            LibraryFunction::ArcNew
            | LibraryFunction::ArcStrongCount
            | LibraryFunction::ArcWeakCount
            | LibraryFunction::ArcDowngrade
            | LibraryFunction::ArcPtrEq
            | LibraryFunction::RcTryUnwrap
            | LibraryFunction::ArcTryUnwrap
            | LibraryFunction::WeakNew
            | LibraryFunction::WeakUpgrade
            | LibraryFunction::WeakStrongCount
            | LibraryFunction::WeakWeakCount
            | LibraryFunction::CellReplace
            | LibraryFunction::CellIntoInner
            | LibraryFunction::CellSwap
            | LibraryFunction::RefCellTryBorrow
            | LibraryFunction::RefCellTryBorrowMut
            | LibraryFunction::RefCellSwap
            | LibraryFunction::RefClone
            | LibraryFunction::RefMap
            | LibraryFunction::MutexNew
            | LibraryFunction::MutexLock
            | LibraryFunction::MutexTryLock
            | LibraryFunction::MutexIntoInner
            | LibraryFunction::RwLockNew
            | LibraryFunction::RwLockRead
            | LibraryFunction::RwLockWrite
            | LibraryFunction::PoisonErrorIntoInner
            | LibraryFunction::PoisonErrorGetRef
            | LibraryFunction::OptionUnwrapUnchecked
            | LibraryFunction::OptionInspect
            | LibraryFunction::OptionAnd
            | LibraryFunction::OptionTranspose
            | LibraryFunction::ResultIsOkAnd
            | LibraryFunction::ResultIsErrAnd
            | LibraryFunction::ResultAsRef
            | LibraryFunction::ResultMapOr
            | LibraryFunction::ResultMapOrElse
            | LibraryFunction::ResultInspect
            | LibraryFunction::ResultInspectErr
            | LibraryFunction::ResultAnd
            | LibraryFunction::ResultOr
            | LibraryFunction::ResultUnwrapUnchecked
            | LibraryFunction::ResultUnwrapErrUnchecked
            | LibraryFunction::ResultUnwrapOrElse
            | LibraryFunction::ResultIter
            | LibraryFunction::ResultTranspose
            | LibraryFunction::ResultFlatten
            | LibraryFunction::ResultCopied
            | LibraryFunction::CmpMaxBy
            | LibraryFunction::CmpMinBy
            | LibraryFunction::CmpMaxByKey
            | LibraryFunction::CmpMinByKey
            | LibraryFunction::StringWithCapacity
            | LibraryFunction::StringFromUtf8
            | LibraryFunction::StringFromUtf8Lossy
            | LibraryFunction::StrFromUtf8
            | LibraryFunction::Utf8ErrorValidUpTo
            | LibraryFunction::Utf8ErrorErrorLen
            | LibraryFunction::FromUtf8ErrorUtf8Error
            | LibraryFunction::FromUtf8ErrorIntoBytes
            | LibraryFunction::FromUtf8ErrorAsBytes
            | LibraryFunction::CowIntoOwned
            | LibraryFunction::CowToMut
            | LibraryFunction::StringAsBytes
            | LibraryFunction::StringIntoBytes
            | LibraryFunction::StrIsCharBoundary
            | LibraryFunction::StrRsplit
            | LibraryFunction::StrRmatches
            | LibraryFunction::StrRmatchIndices
            | LibraryFunction::StrSplitn
            | LibraryFunction::StrRsplitn
            | LibraryFunction::StrSplitInclusive
            | LibraryFunction::StrSplitAsciiWhitespace
            | LibraryFunction::StrSplitTerminator
            | LibraryFunction::StrRsplitTerminator
            | LibraryFunction::StrTrimLeft
            | LibraryFunction::StrTrimRight
            | LibraryFunction::StrTrimAscii
            | LibraryFunction::StrTrimAsciiStart
            | LibraryFunction::StrTrimAsciiEnd
            | LibraryFunction::StrStripCircumfix
            | LibraryFunction::StrTrimPrefix
            | LibraryFunction::StrTrimSuffix
            | LibraryFunction::StrRsplitOnce
            | LibraryFunction::StrMatches
            | LibraryFunction::StrMatchIndices
            | LibraryFunction::StrIsAscii
            | LibraryFunction::StrReplacen
            | LibraryFunction::StrEscapeDebug
            | LibraryFunction::StrFloorCharBoundary
            | LibraryFunction::StrCeilCharBoundary
            | LibraryFunction::StrSplitAt
            | LibraryFunction::StrSplitAtChecked
            | LibraryFunction::CharIsControl
            | LibraryFunction::CharIsDigit
            | LibraryFunction::CharIsAscii
            | LibraryFunction::CharIsAsciiAlphanumeric
            | LibraryFunction::CharIsAsciiOctdigit
            | LibraryFunction::CharIsAsciiHexdigit
            | LibraryFunction::CharIsAsciiGraphic
            | LibraryFunction::CharIsAsciiWhitespace
            | LibraryFunction::CharIsAsciiControl
            | LibraryFunction::CharToAsciiUppercase
            | LibraryFunction::CharToAsciiLowercase
            | LibraryFunction::CharLenUtf16
            | LibraryFunction::CharEscapeDebug
            | LibraryFunction::CharFromU32
            | LibraryFunction::RandomStateNew
            | LibraryFunction::BuildHasherDefaultNew
            | LibraryFunction::BoundMap
            | LibraryFunction::BoundAsRef
            | LibraryFunction::BoundCloned
            | LibraryFunction::SliceCopyFromSlice
            | LibraryFunction::VecFrom
            | LibraryFunction::ArrayLen
            | LibraryFunction::VecAppend
            | LibraryFunction::VecFirst
            | LibraryFunction::VecLast
            | LibraryFunction::SliceFillWith
            | LibraryFunction::SliceRotateRight
            | LibraryFunction::SliceChunksExact
            | LibraryFunction::SliceSplitFirst
            | LibraryFunction::SliceSplitLast
            | LibraryFunction::ArrayMap => {
                return self.module.unsupported(
                    Some(span),
                    &format!("the standard library's `{function:?}`"),
                );
            }
        };
        self.time_call(timed, panics, arguments, span, out)
    }
}
