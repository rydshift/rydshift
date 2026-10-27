//! The standard library's functions that the resolver has nothing to decide about, each the
//! runtime's.

use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::symbol::SpanId;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::Expression as SwiftExpression;

impl Lowering<'_, '_> {
    pub(super) fn library_call(
        &self,
        function: LibraryFunction,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        match function {
            LibraryFunction::DefaultHasherNew => {
                Some(Runtime::DefaultHasher.value().call(Vec::new()))
            }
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
            | LibraryFunction::DurationNew
            | LibraryFunction::DurationFromMicros
            | LibraryFunction::DurationFromNanos
            | LibraryFunction::DurationFromSecsF64
            | LibraryFunction::DurationFromSecsF32
            | LibraryFunction::DurationTryFromSecsF64
            | LibraryFunction::DurationTryFromSecsF32
            | LibraryFunction::DurationIsZero
            | LibraryFunction::DurationSubsecMicros
            | LibraryFunction::DurationSubsecNanos
            | LibraryFunction::DurationAsMicros
            | LibraryFunction::DurationAsNanos
            | LibraryFunction::DurationAsSecsF64
            | LibraryFunction::DurationAsSecsF32
            | LibraryFunction::DurationAbsDiff
            | LibraryFunction::DurationCheckedAdd
            | LibraryFunction::DurationCheckedSub
            | LibraryFunction::DurationCheckedMul
            | LibraryFunction::DurationCheckedDiv
            | LibraryFunction::DurationSaturatingAdd
            | LibraryFunction::DurationSaturatingSub
            | LibraryFunction::DurationSaturatingMul
            | LibraryFunction::DurationMulF64
            | LibraryFunction::DurationDivF64
            | LibraryFunction::DurationDivDurationF64
            | LibraryFunction::InstantNow
            | LibraryFunction::InstantElapsed
            | LibraryFunction::InstantDurationSince
            | LibraryFunction::InstantCheckedDurationSince
            | LibraryFunction::InstantSaturatingDurationSince
            | LibraryFunction::InstantCheckedAdd
            | LibraryFunction::InstantCheckedSub
            | LibraryFunction::SystemTimeNow
            | LibraryFunction::SystemTimeDurationSince
            | LibraryFunction::SystemTimeElapsed
            | LibraryFunction::SystemTimeCheckedAdd
            | LibraryFunction::SystemTimeCheckedSub
            | LibraryFunction::SystemTimeErrorDuration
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
            | LibraryFunction::ArrayMap => self.module.unsupported(
                Some(span),
                &format!("the standard library's `{function:?}`"),
            ),
        }
    }
}
