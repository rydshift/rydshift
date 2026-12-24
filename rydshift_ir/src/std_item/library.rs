//! Functions of the standard library that the resolver has nothing to decide about: the
//! operands, result and process environment say all a back end needs. Each names the Rust
//! function; what it becomes is the back end's business.

parsed_items! {
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum LibraryFunction {
        // Shared pointers, cells and locks
        ArcNew = "alloc::rcs::arc::Arc::new",
        ArcStrongCount = "alloc::rcs::arc::Arc::strong_count",
        ArcWeakCount = "alloc::rcs::arc::Arc::weak_count",
        ArcDowngrade = "alloc::rcs::arc::Arc::downgrade",
        ArcPtrEq = "alloc::rcs::arc::Arc::ptr_eq",
        RcTryUnwrap = "alloc::rcs::rc::Rc::try_unwrap",
        ArcTryUnwrap = "alloc::rcs::arc::Arc::try_unwrap",
        WeakNew = "alloc::rcs::arc::Weak::new",
        WeakUpgrade = "alloc::rcs::arc::Weak::upgrade",
        WeakStrongCount = "alloc::rcs::rc::Weak::strong_count" | "alloc::rcs::arc::Weak::strong_count",
        WeakWeakCount = "alloc::rcs::rc::Weak::weak_count" | "alloc::rcs::arc::Weak::weak_count",
        CellReplace = "core::cell::Cell::replace",
        CellIntoInner = "core::cell::Cell::into_inner",
        CellSwap = "core::cell::Cell::swap",
        RefCellTryBorrow = "core::cell::RefCell::try_borrow",
        RefCellTryBorrowMut = "core::cell::RefCell::try_borrow_mut",
        RefCellSwap = "core::cell::RefCell::swap",
        RefClone = "core::cell::Ref::clone",
        RefMap = "core::cell::Ref::map",
        MutexNew = "std::sync::poison::mutex::Mutex::new",
        MutexLock = "std::sync::poison::mutex::Mutex::lock",
        MutexTryLock = "std::sync::poison::mutex::Mutex::try_lock",
        MutexIntoInner = "std::sync::poison::mutex::Mutex::into_inner",
        MutexIsPoisoned = "std::sync::poison::mutex::Mutex::is_poisoned",
        MutexClearPoison = "std::sync::poison::mutex::Mutex::clear_poison",
        RwLockNew = "std::sync::poison::rwlock::RwLock::new",
        RwLockRead = "std::sync::poison::rwlock::RwLock::read",
        RwLockWrite = "std::sync::poison::rwlock::RwLock::write",
        RwLockTryRead = "std::sync::poison::rwlock::RwLock::try_read",
        RwLockTryWrite = "std::sync::poison::rwlock::RwLock::try_write",
        RwLockIntoInner = "std::sync::poison::rwlock::RwLock::into_inner",
        RwLockIsPoisoned = "std::sync::poison::rwlock::RwLock::is_poisoned",
        RwLockClearPoison = "std::sync::poison::rwlock::RwLock::clear_poison",
        PoisonErrorNew = "std::sync::poison::PoisonError::new",
        PoisonErrorIntoInner = "std::sync::poison::PoisonError::into_inner",
        PoisonErrorGetRef = "std::sync::poison::PoisonError::get_ref",
        // Threads
        ThreadPanicking = "std::thread::functions::panicking",
        // Process
        ProcessId = "std::process::id",
        // `Option` and `Result`
        OptionUnwrapUnchecked = "core::option::Option::unwrap_unchecked",
        OptionInspect = "core::option::Option::inspect",
        OptionAnd = "core::option::Option::and",
        OptionTranspose = "core::option::Option::transpose",
        ResultIsOkAnd = "core::result::Result::is_ok_and",
        ResultIsErrAnd = "core::result::Result::is_err_and",
        ResultAsRef = "core::result::Result::as_ref",
        ResultMapOr = "core::result::Result::map_or",
        ResultMapOrElse = "core::result::Result::map_or_else",
        ResultInspect = "core::result::Result::inspect",
        ResultInspectErr = "core::result::Result::inspect_err",
        ResultAnd = "core::result::Result::and",
        ResultOr = "core::result::Result::or",
        ResultUnwrapUnchecked = "core::result::Result::unwrap_unchecked",
        ResultUnwrapErrUnchecked = "core::result::Result::unwrap_err_unchecked",
        ResultUnwrapOrElse = "core::result::Result::unwrap_or_else",
        ResultIter = "core::result::Result::iter",
        ResultTranspose = "core::result::Result::transpose",
        ResultFlatten = "core::result::Result::flatten",
        ResultCopied = "core::result::Result::copied",
        // Comparisons by a function
        CmpMaxBy = "core::cmp::max_by",
        CmpMinBy = "core::cmp::min_by",
        CmpMaxByKey = "core::cmp::max_by_key",
        CmpMinByKey = "core::cmp::min_by_key",
        // Text
        StringWithCapacity = "alloc::string::String::with_capacity",
        StringFromUtf8 = "alloc::string::String::from_utf8",
        StringFromUtf8Unchecked = "alloc::string::String::from_utf8_unchecked",
        StringFromUtf8Lossy = "alloc::string::String::from_utf8_lossy",
        StrFromUtf8 = "core::str::converts::from_utf8",
        StrFromUtf8Unchecked = "core::str::converts::from_utf8_unchecked",
        Utf8ErrorValidUpTo = "core::str::error::Utf8Error::valid_up_to",
        Utf8ErrorErrorLen = "core::str::error::Utf8Error::error_len",
        FromUtf8ErrorUtf8Error = "alloc::string::FromUtf8Error::utf8_error",
        FromUtf8ErrorIntoBytes = "alloc::string::FromUtf8Error::into_bytes",
        FromUtf8ErrorAsBytes = "alloc::string::FromUtf8Error::as_bytes",
        CowIntoOwned = "alloc::borrow::Cow::into_owned",
        CowToMut = "alloc::borrow::Cow::to_mut",
        StringAsBytes = "alloc::string::String::as_bytes",
        StringIntoBytes = "alloc::string::String::into_bytes",
        StringIntoBoxedStr = "alloc::string::String::into_boxed_str",
        /// A boxed text as a string, whose buffer is the box's: room for exactly the text.
        StrIntoString = "core::str::str::into_string" | "alloc::str::str::into_string",
        StrIsCharBoundary = "core::str::str::is_char_boundary",
        StrRsplit = "core::str::str::rsplit",
        StrRmatches = "core::str::str::rmatches",
        StrRmatchIndices = "core::str::str::rmatch_indices",
        StrSplitn = "core::str::str::splitn",
        StrRsplitn = "core::str::str::rsplitn",
        StrSplitInclusive = "core::str::str::split_inclusive",
        StrSplitAsciiWhitespace = "core::str::str::split_ascii_whitespace",
        StrSplitTerminator = "core::str::str::split_terminator",
        StrRsplitTerminator = "core::str::str::rsplit_terminator",
        StrTrimLeft = "core::str::str::trim_left",
        StrTrimRight = "core::str::str::trim_right",
        StrTrimAscii = "core::str::str::trim_ascii",
        StrTrimAsciiStart = "core::str::str::trim_ascii_start",
        StrTrimAsciiEnd = "core::str::str::trim_ascii_end",
        StrStripCircumfix = "core::str::str::strip_circumfix",
        StrTrimPrefix = "core::str::str::trim_prefix",
        StrTrimSuffix = "core::str::str::trim_suffix",
        StrRsplitOnce = "core::str::str::rsplit_once",
        StrMatches = "core::str::str::matches",
        StrMatchIndices = "core::str::str::match_indices",
        StrIsAscii = "core::str::str::is_ascii",
        StrReplacen = "core::str::str::replacen",
        StrEscapeDebug = "core::str::str::escape_debug",
        StrFloorCharBoundary = "core::str::str::floor_char_boundary",
        StrCeilCharBoundary = "core::str::str::ceil_char_boundary",
        StrSplitAt = "core::str::str::split_at",
        StrSplitAtChecked = "core::str::str::split_at_checked",
        CharIsControl = "core::char::char::is_control",
        CharIsDigit = "core::char::char::is_digit",
        CharIsAscii = "core::char::char::is_ascii",
        CharIsAsciiAlphanumeric = "core::char::char::is_ascii_alphanumeric",
        CharIsAsciiOctdigit = "core::char::char::is_ascii_octdigit",
        CharIsAsciiHexdigit = "core::char::char::is_ascii_hexdigit",
        CharIsAsciiGraphic = "core::char::char::is_ascii_graphic",
        CharIsAsciiWhitespace = "core::char::char::is_ascii_whitespace",
        CharIsAsciiControl = "core::char::char::is_ascii_control",
        CharToAsciiUppercase = "core::char::char::to_ascii_uppercase",
        CharToAsciiLowercase = "core::char::char::to_ascii_lowercase",
        CharLenUtf16 = "core::char::char::len_utf16",
        CharEscapeDebug = "core::char::char::escape_debug",
        CharEscapeDefault = "core::char::char::escape_default",
        CharEscapeUnicode = "core::char::char::escape_unicode",
        CharDecodeUtf16 = "core::char::char::decode_utf16" | "core::char::decode_utf16",
        DecodeUtf16ErrorUnpairedSurrogate = "core::char::decode::DecodeUtf16Error::unpaired_surrogate",
        StrEscapeDefault = "core::str::str::escape_default",
        StrEscapeUnicode = "core::str::str::escape_unicode",
        StrEncodeUtf16 = "core::str::str::encode_utf16",
        SliceEscapeAscii = "core::slice::slice::escape_ascii",
        AsciiEscapeDefault = "core::ascii::escape_default" | "core::num::u8::escape_ascii",
        SliceEqIgnoreAsciiCase = "core::slice::slice::eq_ignore_ascii_case",
        CharsAsStr = "core::str::iter::Chars::as_str",
        /// What a `CharIndices` has not given, as text.
        CharIndicesAsStr = "core::str::iter::CharIndices::as_str",
        /// Where the next character a `CharIndices` gives from the front starts.
        CharIndicesOffset = "core::str::iter::CharIndices::offset",
        /// What a slice's `Iter` or a vector's `IntoIter` has not given, as a slice.
        SliceIterAsSlice = "core::slice::iter::Iter::as_slice"
            | "alloc::vec::into_iter::IntoIter::as_slice",
        /// What a slice's `IterMut` has not given, lent as the slice was.
        SliceIterMutIntoSlice = "core::slice::iter::IterMut::into_slice",
        SliceUtf8Chunks = "core::slice::slice::utf8_chunks",
        Utf8ChunkValid = "core::str::lossy::Utf8Chunk::valid",
        Utf8ChunkInvalid = "core::str::lossy::Utf8Chunk::invalid",
        CharFromU32 = "core::char::char::from_u32"
            | "core::char::convert::from_u32"
            | "core::char::from_u32",
        CharFromU32Unchecked = "core::char::char::from_u32_unchecked"
            | "core::char::convert::from_u32_unchecked"
            | "core::char::from_u32_unchecked",
        // Time
        DurationNew = "core::time::Duration::new",
        DurationFromMicros = "core::time::Duration::from_micros",
        DurationFromNanos = "core::time::Duration::from_nanos",
        DurationFromSecsF64 = "core::time::Duration::from_secs_f64",
        DurationFromSecsF32 = "core::time::Duration::from_secs_f32",
        DurationTryFromSecsF64 = "core::time::Duration::try_from_secs_f64",
        DurationTryFromSecsF32 = "core::time::Duration::try_from_secs_f32",
        DurationIsZero = "core::time::Duration::is_zero",
        DurationSubsecMicros = "core::time::Duration::subsec_micros",
        DurationSubsecNanos = "core::time::Duration::subsec_nanos",
        DurationAsMicros = "core::time::Duration::as_micros",
        DurationAsNanos = "core::time::Duration::as_nanos",
        DurationAsSecsF64 = "core::time::Duration::as_secs_f64",
        DurationAsSecsF32 = "core::time::Duration::as_secs_f32",
        DurationAbsDiff = "core::time::Duration::abs_diff",
        DurationCheckedAdd = "core::time::Duration::checked_add",
        DurationCheckedSub = "core::time::Duration::checked_sub",
        DurationCheckedMul = "core::time::Duration::checked_mul",
        DurationCheckedDiv = "core::time::Duration::checked_div",
        DurationSaturatingAdd = "core::time::Duration::saturating_add",
        DurationSaturatingSub = "core::time::Duration::saturating_sub",
        DurationSaturatingMul = "core::time::Duration::saturating_mul",
        DurationMulF64 = "core::time::Duration::mul_f64",
        DurationDivF64 = "core::time::Duration::div_f64",
        DurationDivDurationF64 = "core::time::Duration::div_duration_f64",
        InstantNow = "std::time::Instant::now",
        InstantElapsed = "std::time::Instant::elapsed",
        InstantDurationSince = "std::time::Instant::duration_since",
        InstantCheckedDurationSince = "std::time::Instant::checked_duration_since",
        InstantSaturatingDurationSince = "std::time::Instant::saturating_duration_since",
        InstantCheckedAdd = "std::time::Instant::checked_add",
        InstantCheckedSub = "std::time::Instant::checked_sub",
        SystemTimeNow = "std::time::SystemTime::now",
        SystemTimeDurationSince = "std::time::SystemTime::duration_since",
        SystemTimeElapsed = "std::time::SystemTime::elapsed",
        SystemTimeCheckedAdd = "std::time::SystemTime::checked_add",
        SystemTimeCheckedSub = "std::time::SystemTime::checked_sub",
        SystemTimeErrorDuration = "std::time::SystemTimeError::duration",
        DefaultHasherNew = "std::hash::random::DefaultHasher::new",
        RandomStateNew = "std::hash::random::RandomState::new",
        BuildHasherDefaultNew = "core::hash::BuildHasherDefault::new",
        // Bounds
        BoundMap = "core::ops::range::Bound::map",
        BoundAsRef = "core::ops::range::Bound::as_ref",
        BoundCloned = "core::ops::range::Bound::cloned",
        // Vectors, slices and arrays
        SliceCopyFromSlice = "core::slice::slice::copy_from_slice",
        SliceCopyWithin = "core::slice::slice::copy_within",
        VecAppend = "alloc::vec::Vec::append",
        SliceFillWith = "core::slice::slice::fill_with",
        SliceRotateRight = "core::slice::slice::rotate_right",
        SliceChunksExact = "core::slice::slice::chunks_exact",
        /// Windows of exactly `size` elements that each change in place, leaving the short tail.
        SliceChunksExactMut = "core::slice::slice::chunks_exact_mut",
        /// Windows of `size` elements that each change in place, the last shorter where the
        /// length is not a multiple.
        SliceChunksMut = "core::slice::slice::chunks_mut",
        SliceSplitFirst = "core::slice::slice::split_first",
        SliceFromRef = "core::slice::raw::from_ref",
        SliceSplitLast = "core::slice::slice::split_last",
        ArrayMap = "core::array::array::map",
        ArrayFromFn = "core::array::from_fn",
    }
}

impl LibraryFunction {
    /// Whether the function never drops a value it is given or holds.
    pub(super) fn keeps_values(self) -> bool {
        // Each of these drops a value it does not return or keep: what it discards, or the
        // elements it writes over.
        !matches!(
            self,
            Self::OptionAnd
                | Self::ResultIsOkAnd
                | Self::ResultIsErrAnd
                | Self::ResultMapOr
                | Self::ResultAnd
                | Self::ResultOr
                | Self::CmpMaxBy
                | Self::CmpMinBy
                | Self::CmpMaxByKey
                | Self::CmpMinByKey
                | Self::SliceFillWith
        )
    }

    /// Whether the function orders two values by a key it computes, which is its third type
    /// argument.
    pub fn orders_by_key(self) -> bool {
        matches!(self, Self::CmpMaxByKey | Self::CmpMinByKey)
    }
}

/// Whether `function` gives a guard of the `Mutex` or the `RwLock` it is called on.
pub fn locks(function: LibraryFunction) -> bool {
    matches!(
        function,
        LibraryFunction::MutexLock
            | LibraryFunction::MutexTryLock
            | LibraryFunction::RwLockRead
            | LibraryFunction::RwLockWrite
            | LibraryFunction::RwLockTryRead
            | LibraryFunction::RwLockTryWrite
    )
}
