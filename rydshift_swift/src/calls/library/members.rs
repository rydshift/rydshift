//! What each function of the library is in the runtime: the member a call of it calls, or a call
//! the lowering makes by hand.

use rydshift_ir::std_item::library::LibraryFunction;

use super::called::{Called, Panics};
use super::special::Special;
use crate::runtime::Runtime;

/// A function of the library: a call of the runtime's member, or one the lowering makes by hand.
pub(super) enum LibraryMember {
    Called(Called, Panics),
    Special(Special),
}

/// The runtime's member a call of `function` calls, or the call the lowering makes of it.
pub(super) fn library_member(function: LibraryFunction) -> LibraryMember {
    match function {
        LibraryFunction::CharEscapeDefault => {
            LibraryMember::Called(Called::Made(Runtime::Char, "escapeDefault"), Panics::Never)
        }
        LibraryFunction::CharEscapeUnicode => {
            LibraryMember::Called(Called::Made(Runtime::Char, "escapeUnicode"), Panics::Never)
        }
        LibraryFunction::DecodeUtf16ErrorUnpairedSurrogate => {
            LibraryMember::Called(Called::Method("unpairedSurrogate"), Panics::Never)
        }
        LibraryFunction::StrEscapeDefault => {
            LibraryMember::Called(Called::Method("escapeDefault"), Panics::Never)
        }
        LibraryFunction::StrEscapeUnicode => {
            LibraryMember::Called(Called::Method("escapeUnicode"), Panics::Never)
        }
        LibraryFunction::StrEncodeUtf16 => {
            LibraryMember::Called(Called::Method("encodeUtf16"), Panics::Never)
        }
        LibraryFunction::Utf8ChunkValid => {
            LibraryMember::Called(Called::Method("valid"), Panics::Never)
        }
        LibraryFunction::Utf8ChunkInvalid => {
            LibraryMember::Called(Called::Method("invalid"), Panics::Never)
        }
        LibraryFunction::CharDecodeUtf16 => LibraryMember::Special(Special::CharDecodeUtf16),
        LibraryFunction::SliceEscapeAscii => LibraryMember::Special(Special::SliceEscapeAscii),
        LibraryFunction::SliceEqIgnoreAsciiCase => LibraryMember::Called(
            Called::Made(Runtime::Slices, "eqIgnoreAsciiCase"),
            Panics::Never,
        ),
        LibraryFunction::CharsAsStr | LibraryFunction::CharIndicesAsStr => {
            LibraryMember::Called(Called::Method("asStr"), Panics::Never)
        }
        LibraryFunction::CharIndicesOffset => {
            LibraryMember::Called(Called::Method("offset"), Panics::Never)
        }
        LibraryFunction::SliceIterAsSlice => {
            LibraryMember::Called(Called::Method("asSlice"), Panics::Never)
        }
        LibraryFunction::SliceIterMutIntoSlice => {
            LibraryMember::Called(Called::Method("intoSlice"), Panics::Never)
        }
        LibraryFunction::AsciiEscapeDefault => LibraryMember::Called(
            Called::Made(Runtime::AsciiEscape, "escapeDefault"),
            Panics::Never,
        ),
        LibraryFunction::CharFromU32Unchecked => LibraryMember::Called(
            Called::Made(Runtime::Char, "fromU32Unchecked"),
            Panics::Never,
        ),
        LibraryFunction::SliceFromRef => {
            LibraryMember::Called(Called::Made(Runtime::Slices, "fromRef"), Panics::Never)
        }
        LibraryFunction::SliceUtf8Chunks => LibraryMember::Special(Special::SliceUtf8Chunks),
        LibraryFunction::RcTryUnwrap | LibraryFunction::ArcTryUnwrap => {
            LibraryMember::Called(Called::Made(Runtime::Rc, "tryUnwrap"), Panics::Never)
        }
        LibraryFunction::WeakStrongCount => {
            LibraryMember::Called(Called::Made(Runtime::Weak, "strongCount"), Panics::Never)
        }
        LibraryFunction::WeakWeakCount => {
            LibraryMember::Called(Called::Made(Runtime::Weak, "weakCount"), Panics::Never)
        }
        LibraryFunction::RefCellSwap => LibraryMember::Called(Called::Method("swap"), Panics::May),
        LibraryFunction::OptionUnwrapUnchecked | LibraryFunction::ResultUnwrapUnchecked => {
            LibraryMember::Called(Called::Method("unwrapUnchecked"), Panics::Never)
        }
        LibraryFunction::ResultUnwrapErrUnchecked => {
            LibraryMember::Called(Called::Method("unwrapErrUnchecked"), Panics::Never)
        }
        LibraryFunction::OptionInspect | LibraryFunction::ResultInspect => {
            LibraryMember::Called(Called::Method("inspect"), Panics::May)
        }
        LibraryFunction::ResultInspectErr => {
            LibraryMember::Called(Called::Method("inspectErr"), Panics::May)
        }
        LibraryFunction::OptionAnd | LibraryFunction::ResultAnd => {
            LibraryMember::Called(Called::Method("and"), Panics::Never)
        }
        LibraryFunction::ResultOr => LibraryMember::Called(Called::Method("or"), Panics::Never),
        LibraryFunction::ResultIsOkAnd => {
            LibraryMember::Called(Called::Method("isOkAnd"), Panics::May)
        }
        LibraryFunction::ResultIsErrAnd => {
            LibraryMember::Called(Called::Method("isErrAnd"), Panics::May)
        }
        LibraryFunction::ResultMapOr => LibraryMember::Called(Called::Method("mapOr"), Panics::May),
        LibraryFunction::ResultMapOrElse => {
            LibraryMember::Called(Called::Method("mapOrElse"), Panics::May)
        }
        LibraryFunction::ResultFlatten => {
            LibraryMember::Called(Called::Method("flatten"), Panics::Never)
        }
        LibraryFunction::StrSplitAsciiWhitespace => {
            LibraryMember::Called(Called::Method("splitAsciiWhitespace"), Panics::Never)
        }
        LibraryFunction::StrTrimAscii => {
            LibraryMember::Called(Called::Method("trimAscii"), Panics::Never)
        }
        LibraryFunction::StrTrimAsciiStart => {
            LibraryMember::Called(Called::Method("trimAsciiStart"), Panics::Never)
        }
        LibraryFunction::StrTrimAsciiEnd => {
            LibraryMember::Called(Called::Method("trimAsciiEnd"), Panics::Never)
        }
        LibraryFunction::StrFloorCharBoundary => {
            LibraryMember::Called(Called::Method("floorCharBoundary"), Panics::Never)
        }
        LibraryFunction::StrCeilCharBoundary => {
            LibraryMember::Called(Called::Method("ceilCharBoundary"), Panics::Never)
        }
        LibraryFunction::CharEscapeDebug => {
            LibraryMember::Called(Called::Made(Runtime::Char, "escapeDebug"), Panics::Never)
        }
        LibraryFunction::BoundMap => LibraryMember::Called(Called::Method("map"), Panics::May),
        LibraryFunction::OptionTranspose | LibraryFunction::ResultTranspose => {
            LibraryMember::Called(Called::Method("transpose"), Panics::Never)
        }
        LibraryFunction::StrIsCharBoundary => {
            LibraryMember::Called(Called::Method("isCharBoundary"), Panics::Never)
        }
        LibraryFunction::StrIsAscii => {
            LibraryMember::Called(Called::Method("isAscii"), Panics::Never)
        }
        LibraryFunction::StrSplitAt => {
            LibraryMember::Called(Called::Method("splitAt"), Panics::May)
        }
        LibraryFunction::StrSplitAtChecked => {
            LibraryMember::Called(Called::Method("splitAtChecked"), Panics::Never)
        }
        LibraryFunction::StrTrimLeft => {
            LibraryMember::Called(Called::Method("trimStart"), Panics::Never)
        }
        LibraryFunction::StrTrimRight => {
            LibraryMember::Called(Called::Method("trimEnd"), Panics::Never)
        }
        LibraryFunction::StringWithCapacity => LibraryMember::Called(
            Called::Made(Runtime::RustString, "withCapacity"),
            Panics::May,
        ),
        LibraryFunction::StringAsBytes | LibraryFunction::FromUtf8ErrorAsBytes => {
            LibraryMember::Called(Called::Method("asBytes"), Panics::Never)
        }
        LibraryFunction::StringFromUtf8 => {
            LibraryMember::Called(Called::Made(Runtime::RustString, "fromUtf8"), Panics::Never)
        }
        LibraryFunction::StringFromUtf8Unchecked => LibraryMember::Called(
            Called::Made(Runtime::RustString, "fromUtf8Unchecked"),
            Panics::Never,
        ),
        LibraryFunction::StrFromUtf8 => {
            LibraryMember::Called(Called::Made(Runtime::Str, "fromUtf8"), Panics::Never)
        }
        LibraryFunction::StrFromUtf8Unchecked => LibraryMember::Called(
            Called::Made(Runtime::Str, "fromUtf8Unchecked"),
            Panics::Never,
        ),
        LibraryFunction::Utf8ErrorValidUpTo => {
            LibraryMember::Called(Called::Method("validUpTo"), Panics::Never)
        }
        LibraryFunction::Utf8ErrorErrorLen => {
            LibraryMember::Called(Called::Method("errorLen"), Panics::Never)
        }
        LibraryFunction::FromUtf8ErrorUtf8Error => {
            LibraryMember::Called(Called::Method("utf8Error"), Panics::Never)
        }
        LibraryFunction::StringIntoBoxedStr => {
            LibraryMember::Called(Called::Method("intoBoxedStr"), Panics::Never)
        }
        LibraryFunction::StrIntoString => LibraryMember::Called(
            Called::Made(Runtime::RustString, "intoString"),
            Panics::Never,
        ),
        LibraryFunction::StringIntoBytes | LibraryFunction::FromUtf8ErrorIntoBytes => {
            LibraryMember::Called(Called::Method("intoBytes"), Panics::Never)
        }
        LibraryFunction::CharFromU32 => {
            LibraryMember::Called(Called::Made(Runtime::Char, "fromU32"), Panics::Never)
        }
        LibraryFunction::CharLenUtf16 => {
            LibraryMember::Called(Called::Made(Runtime::Char, "lenUtf16"), Panics::Never)
        }
        LibraryFunction::CharIsDigit => {
            LibraryMember::Called(Called::Made(Runtime::Char, "isDigit"), Panics::May)
        }
        LibraryFunction::CharIsControl => {
            LibraryMember::Called(Called::Made(Runtime::Char, "isControl"), Panics::Never)
        }
        LibraryFunction::CharIsAscii => {
            LibraryMember::Called(Called::Made(Runtime::Char, "isAscii"), Panics::Never)
        }
        LibraryFunction::CharIsAsciiAlphanumeric => LibraryMember::Called(
            Called::Made(Runtime::Char, "isAsciiAlphanumeric"),
            Panics::Never,
        ),
        LibraryFunction::CharIsAsciiOctdigit => LibraryMember::Called(
            Called::Made(Runtime::Char, "isAsciiOctdigit"),
            Panics::Never,
        ),
        LibraryFunction::CharIsAsciiHexdigit => LibraryMember::Called(
            Called::Made(Runtime::Char, "isAsciiHexdigit"),
            Panics::Never,
        ),
        LibraryFunction::CharIsAsciiGraphic => {
            LibraryMember::Called(Called::Made(Runtime::Char, "isAsciiGraphic"), Panics::Never)
        }
        LibraryFunction::CharIsAsciiWhitespace => LibraryMember::Called(
            Called::Made(Runtime::Char, "isAsciiWhitespace"),
            Panics::Never,
        ),
        LibraryFunction::CharIsAsciiControl => {
            LibraryMember::Called(Called::Made(Runtime::Char, "isAsciiControl"), Panics::Never)
        }
        LibraryFunction::CharToAsciiUppercase => LibraryMember::Called(
            Called::Made(Runtime::Char, "toAsciiUppercase"),
            Panics::Never,
        ),
        LibraryFunction::CharToAsciiLowercase => LibraryMember::Called(
            Called::Made(Runtime::Char, "toAsciiLowercase"),
            Panics::Never,
        ),
        LibraryFunction::ArcStrongCount => {
            LibraryMember::Called(Called::Made(Runtime::Rc, "strongCount"), Panics::Never)
        }
        LibraryFunction::ArcWeakCount => {
            LibraryMember::Called(Called::Made(Runtime::Rc, "weakCount"), Panics::Never)
        }
        LibraryFunction::ArcDowngrade => {
            LibraryMember::Called(Called::Made(Runtime::Rc, "downgrade"), Panics::Never)
        }
        LibraryFunction::ArcPtrEq => {
            LibraryMember::Called(Called::Made(Runtime::Rc, "ptrEq"), Panics::Never)
        }
        LibraryFunction::WeakUpgrade => {
            LibraryMember::Called(Called::Made(Runtime::Weak, "upgrade"), Panics::Never)
        }
        LibraryFunction::MutexLock => LibraryMember::Called(Called::Method("lock"), Panics::May),
        LibraryFunction::MutexTryLock => {
            LibraryMember::Called(Called::Method("tryLock"), Panics::Never)
        }
        LibraryFunction::MutexClearPoison | LibraryFunction::RwLockClearPoison => {
            LibraryMember::Called(Called::Method("clearPoison"), Panics::Never)
        }
        LibraryFunction::RwLockTryRead => {
            LibraryMember::Called(Called::Method("tryRead"), Panics::Never)
        }
        LibraryFunction::RwLockTryWrite => {
            LibraryMember::Called(Called::Method("tryWrite"), Panics::Never)
        }
        // A size of zero panics.
        LibraryFunction::SliceChunksExactMut => {
            LibraryMember::Called(Called::Method("chunksExactMut"), Panics::May)
        }
        LibraryFunction::SliceChunksMut => {
            LibraryMember::Called(Called::Method("chunksMut"), Panics::May)
        }
        LibraryFunction::MutexIntoInner
        | LibraryFunction::RwLockIntoInner
        | LibraryFunction::PoisonErrorIntoInner => {
            LibraryMember::Called(Called::Method("intoInner"), Panics::Never)
        }
        LibraryFunction::RwLockRead => LibraryMember::Called(Called::Method("read"), Panics::May),
        LibraryFunction::RwLockWrite => LibraryMember::Called(Called::Method("write"), Panics::May),
        LibraryFunction::PoisonErrorGetRef => {
            LibraryMember::Called(Called::Method("getRef"), Panics::Never)
        }
        LibraryFunction::CellReplace => {
            LibraryMember::Called(Called::Method("replace"), Panics::Never)
        }
        LibraryFunction::CellIntoInner => {
            LibraryMember::Called(Called::Method("intoInner"), Panics::Never)
        }
        LibraryFunction::CellSwap => LibraryMember::Called(Called::Method("swap"), Panics::Never),
        LibraryFunction::RefCellTryBorrow => {
            LibraryMember::Called(Called::Method("tryBorrow"), Panics::Never)
        }
        LibraryFunction::RefCellTryBorrowMut => {
            LibraryMember::Called(Called::Method("tryBorrowMut"), Panics::Never)
        }
        LibraryFunction::RefClone => {
            LibraryMember::Called(Called::Made(Runtime::Ref, "clone"), Panics::Never)
        }
        LibraryFunction::RefMap => {
            LibraryMember::Called(Called::Made(Runtime::Ref, "map"), Panics::May)
        }
        LibraryFunction::StringFromUtf8Lossy => LibraryMember::Called(
            Called::Made(Runtime::RustString, "fromUtf8Lossy"),
            Panics::May,
        ),
        LibraryFunction::StrEscapeDebug => {
            LibraryMember::Called(Called::Method("escapeDebug"), Panics::Never)
        }
        LibraryFunction::DurationNew => {
            LibraryMember::Called(Called::Made(Runtime::RustDuration, "new"), Panics::May)
        }
        LibraryFunction::DurationFromMicros => LibraryMember::Called(
            Called::Made(Runtime::RustDuration, "fromMicros"),
            Panics::Never,
        ),
        LibraryFunction::DurationFromNanos => LibraryMember::Called(
            Called::Made(Runtime::RustDuration, "fromNanos"),
            Panics::Never,
        ),
        LibraryFunction::DurationFromSecsF64 => LibraryMember::Called(
            Called::Made(Runtime::RustDuration, "fromSecsF64"),
            Panics::May,
        ),
        LibraryFunction::DurationFromSecsF32 => LibraryMember::Called(
            Called::Made(Runtime::RustDuration, "fromSecsF32"),
            Panics::May,
        ),
        LibraryFunction::DurationTryFromSecsF64 => LibraryMember::Called(
            Called::Made(Runtime::RustDuration, "tryFromSecsF64"),
            Panics::Never,
        ),
        LibraryFunction::DurationTryFromSecsF32 => LibraryMember::Called(
            Called::Made(Runtime::RustDuration, "tryFromSecsF32"),
            Panics::Never,
        ),
        LibraryFunction::InstantNow => {
            LibraryMember::Called(Called::Made(Runtime::Instant, "now"), Panics::May)
        }
        LibraryFunction::SystemTimeNow => {
            LibraryMember::Called(Called::Made(Runtime::SystemTime, "now"), Panics::May)
        }
        LibraryFunction::DurationIsZero => {
            LibraryMember::Called(Called::Method("isZero"), Panics::Never)
        }
        LibraryFunction::DurationSubsecMicros => {
            LibraryMember::Called(Called::Method("subsecMicros"), Panics::Never)
        }
        LibraryFunction::DurationSubsecNanos => {
            LibraryMember::Called(Called::Method("subsecNanos"), Panics::Never)
        }
        LibraryFunction::DurationAsMicros => {
            LibraryMember::Called(Called::Method("asMicros"), Panics::Never)
        }
        LibraryFunction::DurationAsNanos => {
            LibraryMember::Called(Called::Method("asNanos"), Panics::Never)
        }
        LibraryFunction::DurationAsSecsF64 => {
            LibraryMember::Called(Called::Method("asSecsF64"), Panics::Never)
        }
        LibraryFunction::DurationAsSecsF32 => {
            LibraryMember::Called(Called::Method("asSecsF32"), Panics::Never)
        }
        LibraryFunction::DurationAbsDiff => {
            LibraryMember::Called(Called::Method("absDiff"), Panics::Never)
        }
        LibraryFunction::DurationCheckedAdd => {
            LibraryMember::Called(Called::Method("checkedAdd"), Panics::Never)
        }
        LibraryFunction::DurationCheckedSub => {
            LibraryMember::Called(Called::Method("checkedSub"), Panics::Never)
        }
        LibraryFunction::DurationCheckedMul => {
            LibraryMember::Called(Called::Method("checkedMul"), Panics::Never)
        }
        LibraryFunction::DurationCheckedDiv => {
            LibraryMember::Called(Called::Method("checkedDiv"), Panics::Never)
        }
        LibraryFunction::DurationSaturatingAdd => {
            LibraryMember::Called(Called::Method("saturatingAdd"), Panics::Never)
        }
        LibraryFunction::DurationSaturatingSub => {
            LibraryMember::Called(Called::Method("saturatingSub"), Panics::Never)
        }
        LibraryFunction::DurationSaturatingMul => {
            LibraryMember::Called(Called::Method("saturatingMul"), Panics::Never)
        }
        LibraryFunction::DurationMulF64 => {
            LibraryMember::Called(Called::Method("mulF64"), Panics::May)
        }
        LibraryFunction::DurationDivF64 => {
            LibraryMember::Called(Called::Method("divF64"), Panics::May)
        }
        LibraryFunction::DurationDivDurationF64 => {
            LibraryMember::Called(Called::Method("divDurationF64"), Panics::Never)
        }
        LibraryFunction::InstantElapsed => {
            LibraryMember::Called(Called::Method("elapsed"), Panics::May)
        }
        LibraryFunction::InstantDurationSince => {
            LibraryMember::Called(Called::Method("durationSince"), Panics::Never)
        }
        LibraryFunction::InstantCheckedDurationSince => {
            LibraryMember::Called(Called::Method("checkedDurationSince"), Panics::Never)
        }
        LibraryFunction::InstantSaturatingDurationSince => {
            LibraryMember::Called(Called::Method("saturatingDurationSince"), Panics::Never)
        }
        LibraryFunction::InstantCheckedAdd => {
            LibraryMember::Called(Called::Method("checkedAdd"), Panics::Never)
        }
        LibraryFunction::InstantCheckedSub => {
            LibraryMember::Called(Called::Method("checkedSub"), Panics::Never)
        }
        LibraryFunction::SystemTimeDurationSince => {
            LibraryMember::Called(Called::Method("durationSince"), Panics::Never)
        }
        LibraryFunction::SystemTimeElapsed => {
            LibraryMember::Called(Called::Method("elapsed"), Panics::May)
        }
        LibraryFunction::SystemTimeCheckedAdd => {
            LibraryMember::Called(Called::Method("checkedAdd"), Panics::Never)
        }
        LibraryFunction::SystemTimeCheckedSub => {
            LibraryMember::Called(Called::Method("checkedSub"), Panics::Never)
        }
        LibraryFunction::SystemTimeErrorDuration => {
            LibraryMember::Called(Called::Method("duration"), Panics::Never)
        }
        LibraryFunction::SliceRotateRight => {
            LibraryMember::Called(Called::Method("rotateRight"), Panics::May)
        }
        LibraryFunction::VecAppend => LibraryMember::Called(Called::Method("append"), Panics::May),
        LibraryFunction::ThreadPanicking => LibraryMember::Special(Special::ThreadPanicking),
        LibraryFunction::ProcessId => LibraryMember::Special(Special::ProcessId),
        LibraryFunction::DefaultHasherNew => LibraryMember::Special(Special::DefaultHasherNew),
        LibraryFunction::StrRsplit => LibraryMember::Special(Special::StrRsplit),
        LibraryFunction::StrSplitn => LibraryMember::Special(Special::StrSplitn),
        LibraryFunction::StrRsplitn => LibraryMember::Special(Special::StrRsplitn),
        LibraryFunction::StrSplitTerminator => LibraryMember::Special(Special::StrSplitTerminator),
        LibraryFunction::StrRsplitTerminator => {
            LibraryMember::Special(Special::StrRsplitTerminator)
        }
        LibraryFunction::StrSplitInclusive => LibraryMember::Special(Special::StrSplitInclusive),
        LibraryFunction::StrMatches => LibraryMember::Special(Special::StrMatches),
        LibraryFunction::StrRmatches => LibraryMember::Special(Special::StrRmatches),
        LibraryFunction::StrMatchIndices => LibraryMember::Special(Special::StrMatchIndices),
        LibraryFunction::StrRmatchIndices => LibraryMember::Special(Special::StrRmatchIndices),
        LibraryFunction::StrRsplitOnce => LibraryMember::Special(Special::StrRsplitOnce),
        LibraryFunction::StrReplacen => LibraryMember::Special(Special::StrReplacen),
        LibraryFunction::ResultAsRef => LibraryMember::Special(Special::ResultAsRef),
        LibraryFunction::ResultCopied => LibraryMember::Special(Special::ResultCopied),
        LibraryFunction::ArrayFromFn => LibraryMember::Special(Special::ArrayFromFn),
        LibraryFunction::WeakNew
        | LibraryFunction::RandomStateNew
        | LibraryFunction::BuildHasherDefaultNew => LibraryMember::Special(Special::WeakNew),
        LibraryFunction::ArrayMap => LibraryMember::Special(Special::ArrayMap),
        LibraryFunction::ResultIter => LibraryMember::Special(Special::ResultIter),
        LibraryFunction::CowIntoOwned => LibraryMember::Special(Special::CowIntoOwned),
        LibraryFunction::CowToMut => LibraryMember::Special(Special::CowToMut),
        LibraryFunction::BoundAsRef => LibraryMember::Special(Special::BoundAsRef),
        LibraryFunction::BoundCloned => LibraryMember::Special(Special::BoundCloned),
        LibraryFunction::ArcNew => LibraryMember::Special(Special::ArcNew),
        LibraryFunction::MutexNew | LibraryFunction::RwLockNew => {
            LibraryMember::Special(Special::MutexNew)
        }
        LibraryFunction::MutexIsPoisoned | LibraryFunction::RwLockIsPoisoned => {
            LibraryMember::Special(Special::MutexIsPoisoned)
        }
        LibraryFunction::PoisonErrorNew => LibraryMember::Special(Special::PoisonErrorNew),
        LibraryFunction::ResultUnwrapOrElse => LibraryMember::Special(Special::ResultUnwrapOrElse),
        LibraryFunction::CmpMaxBy => LibraryMember::Special(Special::CmpMaxBy),
        LibraryFunction::CmpMinBy => LibraryMember::Special(Special::CmpMinBy),
        LibraryFunction::CmpMaxByKey => LibraryMember::Special(Special::CmpMaxByKey),
        LibraryFunction::CmpMinByKey => LibraryMember::Special(Special::CmpMinByKey),
        LibraryFunction::SliceChunksExact => LibraryMember::Special(Special::SliceChunksExact),
        LibraryFunction::StrStripCircumfix => LibraryMember::Special(Special::StrStripCircumfix),
        LibraryFunction::StrTrimPrefix => LibraryMember::Special(Special::StrTrimPrefix),
        LibraryFunction::StrTrimSuffix => LibraryMember::Special(Special::StrTrimSuffix),
        LibraryFunction::SliceCopyFromSlice => LibraryMember::Special(Special::SliceCopyFromSlice),
        LibraryFunction::SliceCopyWithin => LibraryMember::Special(Special::SliceCopyWithin),
        LibraryFunction::SliceFillWith => LibraryMember::Special(Special::SliceFillWith),
        LibraryFunction::SliceSplitFirst => LibraryMember::Special(Special::SliceSplitFirst),
        LibraryFunction::SliceSplitLast => LibraryMember::Special(Special::SliceSplitLast),
    }
}
