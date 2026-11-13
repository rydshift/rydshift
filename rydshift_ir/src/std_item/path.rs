//! `std::path` and the operating system's text of `std::ffi`: the types, each held as the bytes
//! of the text, and the functions of each.

/// A type of `std::path`, or of `std::ffi`'s operating-system text, other than an iterator.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum PathType {
    /// `ffi::OsStr` and `ffi::OsString`, the bytes and the vector that owns them.
    OsStr,
    OsString,
    /// `path::Path` and `path::PathBuf`, an `OsStr` and an `OsString` read as components.
    Path,
    PathBuf,
    /// `path::Component`, `path::Prefix` and `path::PrefixComponent`: a part of a path, and the
    /// start of a Windows path, which no path of a Unix target has.
    Component,
    Prefix,
    PrefixComponent,
    /// `path::Display` and `ffi::os_str::Display`, the text as it is written.
    Display,
    /// `path::StripPrefixError` and `path::NormalizeError`.
    StripPrefixError,
    NormalizeError,
}

impl PathType {
    /// The type a definition path names.
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "std::ffi::os_str::OsStr" => Self::OsStr,
            "std::ffi::os_str::OsString" => Self::OsString,
            "std::path::Path" => Self::Path,
            "std::path::PathBuf" => Self::PathBuf,
            "std::path::Component" => Self::Component,
            "std::path::Prefix" => Self::Prefix,
            "std::path::PrefixComponent" => Self::PrefixComponent,
            "std::path::Display" | "std::ffi::os_str::Display" => Self::Display,
            "std::path::StripPrefixError" => Self::StripPrefixError,
            "std::path::NormalizeError" => Self::NormalizeError,
            _ => return None,
        })
    }

    /// Whether it is the text or what owns it: an `OsStr`, a `Path` or the buffer of either.
    pub const fn is_text(self) -> bool {
        matches!(
            self,
            Self::OsStr | Self::OsString | Self::Path | Self::PathBuf
        )
    }

    /// Whether it owns its bytes in a buffer whose room grows: an `OsString` or a `PathBuf`.
    pub const fn owns(self) -> bool {
        matches!(self, Self::OsString | Self::PathBuf)
    }

    /// Whether it is read as a path, whose comparisons are of its components.
    pub const fn is_path(self) -> bool {
        matches!(self, Self::Path | Self::PathBuf)
    }
}

parsed_items! {
    /// A function of `std::path` or of `std::ffi`'s operating-system text.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum PathFunction {
        OsStrNew = "std::ffi::os_str::OsStr::new",
        OsStrFromEncodedBytes = "std::ffi::os_str::OsStr::from_encoded_bytes_unchecked",
        OsStrToStr = "std::ffi::os_str::OsStr::to_str",
        OsStrToStringLossy = "std::ffi::os_str::OsStr::to_string_lossy",
        OsStrToOsString = "std::ffi::os_str::OsStr::to_os_string",
        OsStrIsEmpty = "std::ffi::os_str::OsStr::is_empty",
        OsStrLen = "std::ffi::os_str::OsStr::len",
        OsStrIntoOsString = "std::ffi::os_str::OsStr::into_os_string",
        OsStrSplitAt = "std::ffi::os_str::OsStr::split_at",
        OsStrSplitAtChecked = "std::ffi::os_str::OsStr::split_at_checked",
        OsStrAsEncodedBytes = "std::ffi::os_str::OsStr::as_encoded_bytes",
        OsStrSliceEncodedBytes = "std::ffi::os_str::OsStr::slice_encoded_bytes",
        OsStrMakeAsciiLowercase = "std::ffi::os_str::OsStr::make_ascii_lowercase",
        OsStrMakeAsciiUppercase = "std::ffi::os_str::OsStr::make_ascii_uppercase",
        OsStrToAsciiLowercase = "std::ffi::os_str::OsStr::to_ascii_lowercase",
        OsStrToAsciiUppercase = "std::ffi::os_str::OsStr::to_ascii_uppercase",
        OsStrIsAscii = "std::ffi::os_str::OsStr::is_ascii",
        OsStrEqIgnoreAsciiCase = "std::ffi::os_str::OsStr::eq_ignore_ascii_case",
        OsStrDisplay = "std::ffi::os_str::OsStr::display",
        OsStrAsOsStr = "std::ffi::os_str::OsStr::as_os_str",
        OsStrAsBytes = "std::os::unix::ffi::os_str::OsStrExt::as_bytes",
        OsStrFromBytes = "std::os::unix::ffi::os_str::OsStrExt::from_bytes",
        OsStringNew = "std::ffi::os_str::OsString::new",
        OsStringFromEncodedBytes = "std::ffi::os_str::OsString::from_encoded_bytes_unchecked",
        OsStringFromVec = "std::os::unix::ffi::os_str::OsStringExt::from_vec",
        OsStringIntoVec = "std::os::unix::ffi::os_str::OsStringExt::into_vec",
        OsStringAsOsStr = "std::ffi::os_str::OsString::as_os_str",
        OsStringIntoEncodedBytes = "std::ffi::os_str::OsString::into_encoded_bytes",
        OsStringIntoString = "std::ffi::os_str::OsString::into_string",
        OsStringPush = "std::ffi::os_str::OsString::push",
        OsStringWithCapacity = "std::ffi::os_str::OsString::with_capacity",
        OsStringClear = "std::ffi::os_str::OsString::clear",
        OsStringCapacity = "std::ffi::os_str::OsString::capacity",
        OsStringReserve = "std::ffi::os_str::OsString::reserve",
        OsStringTryReserve = "std::ffi::os_str::OsString::try_reserve",
        OsStringReserveExact = "std::ffi::os_str::OsString::reserve_exact",
        OsStringTryReserveExact = "std::ffi::os_str::OsString::try_reserve_exact",
        OsStringShrinkToFit = "std::ffi::os_str::OsString::shrink_to_fit",
        OsStringShrinkTo = "std::ffi::os_str::OsString::shrink_to",
        OsStringIntoBoxedOsStr = "std::ffi::os_str::OsString::into_boxed_os_str",
        OsStringLeak = "std::ffi::os_str::OsString::leak",
        OsStringTruncate = "std::ffi::os_str::OsString::truncate",
        PathNew = "std::path::Path::new",
        PathAsOsStr = "std::path::Path::as_os_str",
        PathAsMutOsStr = "std::path::Path::as_mut_os_str",
        PathToStr = "std::path::Path::to_str",
        PathToStringLossy = "std::path::Path::to_string_lossy",
        PathToPathBuf = "std::path::Path::to_path_buf",
        PathIsAbsolute = "std::path::Path::is_absolute",
        PathIsRelative = "std::path::Path::is_relative",
        PathHasRoot = "std::path::Path::has_root",
        PathParent = "std::path::Path::parent",
        PathAncestors = "std::path::Path::ancestors",
        PathFileName = "std::path::Path::file_name",
        PathStripPrefix = "std::path::Path::strip_prefix",
        PathTrimPrefix = "std::path::Path::trim_prefix",
        PathStartsWith = "std::path::Path::starts_with",
        PathEndsWith = "std::path::Path::ends_with",
        PathIsEmpty = "std::path::Path::is_empty",
        PathFileStem = "std::path::Path::file_stem",
        PathFilePrefix = "std::path::Path::file_prefix",
        PathExtension = "std::path::Path::extension",
        PathHasTrailingSep = "std::path::Path::has_trailing_sep",
        PathWithTrailingSep = "std::path::Path::with_trailing_sep",
        PathTrimTrailingSep = "std::path::Path::trim_trailing_sep",
        PathJoin = "std::path::Path::join",
        PathWithFileName = "std::path::Path::with_file_name",
        PathWithExtension = "std::path::Path::with_extension",
        PathWithAddedExtension = "std::path::Path::with_added_extension",
        PathComponents = "std::path::Path::components",
        PathIter = "std::path::Path::iter",
        PathDisplay = "std::path::Path::display",
        PathAsPath = "std::path::Path::as_path",
        PathIntoPathBuf = "std::path::Path::into_path_buf",
        PathNormalizeLexically = "std::path::Path::normalize_lexically",
        PathBufNew = "std::path::PathBuf::new",
        PathBufWithCapacity = "std::path::PathBuf::with_capacity",
        PathBufAsPath = "std::path::PathBuf::as_path",
        PathBufLeak = "std::path::PathBuf::leak",
        PathBufPush = "std::path::PathBuf::push",
        PathBufPop = "std::path::PathBuf::pop",
        PathBufSetTrailingSep = "std::path::PathBuf::set_trailing_sep",
        PathBufPushTrailingSep = "std::path::PathBuf::push_trailing_sep",
        PathBufPopTrailingSep = "std::path::PathBuf::pop_trailing_sep",
        PathBufSetFileName = "std::path::PathBuf::set_file_name",
        PathBufSetExtension = "std::path::PathBuf::set_extension",
        PathBufAddExtension = "std::path::PathBuf::add_extension",
        PathBufAsMutOsString = "std::path::PathBuf::as_mut_os_string",
        PathBufIntoOsString = "std::path::PathBuf::into_os_string",
        PathBufIntoString = "std::path::PathBuf::into_string",
        PathBufIntoBoxedPath = "std::path::PathBuf::into_boxed_path",
        PathBufCapacity = "std::path::PathBuf::capacity",
        PathBufClear = "std::path::PathBuf::clear",
        PathBufReserve = "std::path::PathBuf::reserve",
        PathBufTryReserve = "std::path::PathBuf::try_reserve",
        PathBufReserveExact = "std::path::PathBuf::reserve_exact",
        PathBufTryReserveExact = "std::path::PathBuf::try_reserve_exact",
        PathBufShrinkToFit = "std::path::PathBuf::shrink_to_fit",
        PathBufShrinkTo = "std::path::PathBuf::shrink_to",
        ComponentAsOsStr = "std::path::Component::as_os_str",
        PrefixComponentKind = "std::path::PrefixComponent::kind",
        PrefixComponentAsOsStr = "std::path::PrefixComponent::as_os_str",
        PrefixIsVerbatim = "std::path::Prefix::is_verbatim",
        ComponentsAsPath = "std::path::Components::as_path",
        IterAsPath = "std::path::Iter::as_path",
        IsSeparator = "std::path::is_separator",
    }
}

/// What the runtime's function of a path function is, and how it is handed its operands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PathLowering {
    /// The bytes it is handed, as they are: a view of the same text, or of the same vector.
    Same,
    /// A function of the `OsStr` namespace, handed the operands.
    OsStr(&'static str),
    /// A function of the `Path` namespace, handed the operands.
    Path(&'static str),
    /// A function of the `PathComponent`, `PathPrefix` or `PathPrefixComponent` namespace.
    Component(&'static str),
    Prefix(&'static str),
    PrefixComponent(&'static str),
    /// `as_path` of a path's iterator.
    AsPath,
    /// A function that makes text its result: `to_string_lossy` and `into_string`, whose string
    /// is held as the program holds strings.
    Text(TextResult),
    /// `is_separator`: whether the `char` is `/`.
    IsSeparator,
}

/// A path function whose result holds a `String`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TextResult {
    ToStringLossy,
    IntoString,
}

impl PathFunction {
    /// How the function is lowered.
    pub const fn lowering(self) -> PathLowering {
        use PathLowering::{AsPath, Component, OsStr, Path, Same, Text};
        match self {
            Self::OsStrNew
            | Self::OsStrAsEncodedBytes
            | Self::OsStrAsOsStr
            | Self::OsStrAsBytes
            | Self::OsStrDisplay
            | Self::OsStringFromEncodedBytes
            | Self::OsStringFromVec
            | Self::OsStringIntoVec
            | Self::OsStringAsOsStr
            | Self::OsStringIntoEncodedBytes
            | Self::OsStringLeak
            | Self::PathNew
            | Self::PathAsOsStr
            | Self::PathAsMutOsStr
            | Self::PathDisplay
            | Self::PathAsPath
            | Self::PathBufAsPath
            | Self::PathBufLeak
            | Self::PathBufAsMutOsString
            | Self::PathBufIntoOsString => Same,
            // A slice of bytes may be a window of the bytes it borrows, which the text is a copy of.
            Self::OsStrFromEncodedBytes | Self::OsStrFromBytes => OsStr("fromBytes"),
            Self::OsStrToStr | Self::PathToStr => OsStr("toStr"),
            Self::OsStrToStringLossy | Self::PathToStringLossy => Text(TextResult::ToStringLossy),
            Self::OsStringIntoString | Self::PathBufIntoString => Text(TextResult::IntoString),
            Self::OsStrToOsString | Self::PathToPathBuf => OsStr("toOsString"),
            Self::OsStrIsEmpty => OsStr("isEmpty"),
            Self::OsStrLen => OsStr("len"),
            Self::OsStrIntoOsString | Self::PathIntoPathBuf => OsStr("fromBoxed"),
            Self::OsStrSplitAt => OsStr("splitAt"),
            Self::OsStrSplitAtChecked => OsStr("splitAtChecked"),
            Self::OsStrSliceEncodedBytes => OsStr("sliceEncodedBytes"),
            Self::OsStrMakeAsciiLowercase => OsStr("makeAsciiLowercase"),
            Self::OsStrMakeAsciiUppercase => OsStr("makeAsciiUppercase"),
            Self::OsStrToAsciiLowercase => OsStr("toAsciiLowercase"),
            Self::OsStrToAsciiUppercase => OsStr("toAsciiUppercase"),
            Self::OsStrIsAscii => OsStr("isAscii"),
            Self::OsStrEqIgnoreAsciiCase => OsStr("eqIgnoreAsciiCase"),
            Self::OsStringNew | Self::PathBufNew => OsStr("new"),
            Self::OsStringPush => OsStr("push"),
            Self::OsStringWithCapacity | Self::PathBufWithCapacity => OsStr("withCapacity"),
            Self::OsStringClear | Self::PathBufClear => OsStr("clear"),
            Self::OsStringCapacity | Self::PathBufCapacity => OsStr("capacity"),
            Self::OsStringReserve | Self::PathBufReserve => OsStr("reserve"),
            Self::OsStringTryReserve | Self::PathBufTryReserve => OsStr("tryReserve"),
            Self::OsStringReserveExact | Self::PathBufReserveExact => OsStr("reserveExact"),
            Self::OsStringTryReserveExact | Self::PathBufTryReserveExact => {
                OsStr("tryReserveExact")
            }
            Self::OsStringShrinkToFit | Self::PathBufShrinkToFit => OsStr("shrinkToFit"),
            Self::OsStringShrinkTo | Self::PathBufShrinkTo => OsStr("shrinkTo"),
            Self::OsStringIntoBoxedOsStr | Self::PathBufIntoBoxedPath => OsStr("intoBoxed"),
            Self::OsStringTruncate => OsStr("truncate"),
            Self::PathIsAbsolute => Path("isAbsolute"),
            Self::PathIsRelative => Path("isRelative"),
            Self::PathHasRoot => Path("hasRoot"),
            Self::PathParent => Path("parent"),
            Self::PathAncestors => Path("ancestors"),
            Self::PathFileName => Path("fileName"),
            Self::PathStripPrefix => Path("stripPrefix"),
            Self::PathTrimPrefix => Path("trimPrefix"),
            Self::PathStartsWith => Path("startsWith"),
            Self::PathEndsWith => Path("endsWith"),
            Self::PathIsEmpty => Path("isEmpty"),
            Self::PathFileStem => Path("fileStem"),
            Self::PathFilePrefix => Path("filePrefix"),
            Self::PathExtension => Path("extension"),
            Self::PathHasTrailingSep => Path("hasTrailingSep"),
            Self::PathWithTrailingSep => Path("withTrailingSep"),
            Self::PathTrimTrailingSep => Path("trimTrailingSep"),
            Self::PathJoin => Path("join"),
            Self::PathWithFileName => Path("withFileName"),
            Self::PathWithExtension => Path("withExtension"),
            Self::PathWithAddedExtension => Path("withAddedExtension"),
            Self::PathComponents => Path("components"),
            Self::PathIter => Path("iter"),
            Self::PathNormalizeLexically => Path("normalizeLexically"),
            Self::PathBufPush => Path("push"),
            Self::PathBufPop => Path("pop"),
            Self::PathBufSetTrailingSep => Path("setTrailingSep"),
            Self::PathBufPushTrailingSep => Path("pushTrailingSep"),
            Self::PathBufPopTrailingSep => Path("popTrailingSep"),
            Self::PathBufSetFileName => Path("setFileName"),
            Self::PathBufSetExtension => Path("setExtension"),
            Self::PathBufAddExtension => Path("addExtension"),
            Self::ComponentAsOsStr => Component("asOsStr"),
            Self::PrefixComponentKind => PathLowering::PrefixComponent("kind"),
            Self::PrefixComponentAsOsStr => PathLowering::PrefixComponent("asOsStr"),
            Self::PrefixIsVerbatim => PathLowering::Prefix("isVerbatim"),
            Self::ComponentsAsPath | Self::IterAsPath => AsPath,
            Self::IsSeparator => PathLowering::IsSeparator,
        }
    }

    /// Whether the function changes the text its first operand borrows mutably.
    pub const fn changes_receiver(self) -> bool {
        matches!(
            self,
            Self::OsStrMakeAsciiLowercase
                | Self::OsStrMakeAsciiUppercase
                | Self::OsStringPush
                | Self::OsStringClear
                | Self::OsStringReserve
                | Self::OsStringTryReserve
                | Self::OsStringReserveExact
                | Self::OsStringTryReserveExact
                | Self::OsStringShrinkToFit
                | Self::OsStringShrinkTo
                | Self::OsStringTruncate
                | Self::PathBufPush
                | Self::PathBufPop
                | Self::PathBufSetTrailingSep
                | Self::PathBufPushTrailingSep
                | Self::PathBufPopTrailingSep
                | Self::PathBufSetFileName
                | Self::PathBufSetExtension
                | Self::PathBufAddExtension
                | Self::PathBufClear
                | Self::PathBufReserve
                | Self::PathBufTryReserve
                | Self::PathBufReserveExact
                | Self::PathBufTryReserveExact
                | Self::PathBufShrinkToFit
                | Self::PathBufShrinkTo
        )
    }

    /// Whether the function takes by value what it views as text, which it then drops: any
    /// function bounded by `AsRef` but the two `new`s, which borrow it.
    pub const fn takes_viewed_value(self) -> bool {
        matches!(self.viewed_operand(), Some(1))
    }

    /// Which operand is a value of a type the function bounds by `AsRef<OsStr>` or
    /// `AsRef<Path>`, which it views as the text.
    pub const fn viewed_operand(self) -> Option<usize> {
        match self {
            Self::OsStrNew | Self::PathNew => Some(0),
            Self::OsStringPush
            | Self::OsStrEqIgnoreAsciiCase
            | Self::PathStripPrefix
            | Self::PathTrimPrefix
            | Self::PathStartsWith
            | Self::PathEndsWith
            | Self::PathJoin
            | Self::PathWithFileName
            | Self::PathWithExtension
            | Self::PathWithAddedExtension
            | Self::PathBufPush
            | Self::PathBufSetFileName
            | Self::PathBufSetExtension
            | Self::PathBufAddExtension => Some(1),
            Self::OsStrFromEncodedBytes
            | Self::OsStrToStr
            | Self::OsStrToStringLossy
            | Self::OsStrToOsString
            | Self::OsStrIsEmpty
            | Self::OsStrLen
            | Self::OsStrIntoOsString
            | Self::OsStrSplitAt
            | Self::OsStrSplitAtChecked
            | Self::OsStrAsEncodedBytes
            | Self::OsStrSliceEncodedBytes
            | Self::OsStrMakeAsciiLowercase
            | Self::OsStrMakeAsciiUppercase
            | Self::OsStrToAsciiLowercase
            | Self::OsStrToAsciiUppercase
            | Self::OsStrIsAscii
            | Self::OsStrDisplay
            | Self::OsStrAsOsStr
            | Self::OsStrAsBytes
            | Self::OsStrFromBytes
            | Self::OsStringNew
            | Self::OsStringFromEncodedBytes
            | Self::OsStringFromVec
            | Self::OsStringIntoVec
            | Self::OsStringAsOsStr
            | Self::OsStringIntoEncodedBytes
            | Self::OsStringIntoString
            | Self::OsStringWithCapacity
            | Self::OsStringClear
            | Self::OsStringCapacity
            | Self::OsStringReserve
            | Self::OsStringTryReserve
            | Self::OsStringReserveExact
            | Self::OsStringTryReserveExact
            | Self::OsStringShrinkToFit
            | Self::OsStringShrinkTo
            | Self::OsStringIntoBoxedOsStr
            | Self::OsStringLeak
            | Self::OsStringTruncate
            | Self::PathAsOsStr
            | Self::PathAsMutOsStr
            | Self::PathToStr
            | Self::PathToStringLossy
            | Self::PathToPathBuf
            | Self::PathIsAbsolute
            | Self::PathIsRelative
            | Self::PathHasRoot
            | Self::PathParent
            | Self::PathAncestors
            | Self::PathFileName
            | Self::PathIsEmpty
            | Self::PathFileStem
            | Self::PathFilePrefix
            | Self::PathExtension
            | Self::PathHasTrailingSep
            | Self::PathWithTrailingSep
            | Self::PathTrimTrailingSep
            | Self::PathComponents
            | Self::PathIter
            | Self::PathDisplay
            | Self::PathAsPath
            | Self::PathIntoPathBuf
            | Self::PathNormalizeLexically
            | Self::PathBufNew
            | Self::PathBufWithCapacity
            | Self::PathBufAsPath
            | Self::PathBufLeak
            | Self::PathBufPop
            | Self::PathBufSetTrailingSep
            | Self::PathBufPushTrailingSep
            | Self::PathBufPopTrailingSep
            | Self::PathBufAsMutOsString
            | Self::PathBufIntoOsString
            | Self::PathBufIntoString
            | Self::PathBufIntoBoxedPath
            | Self::PathBufCapacity
            | Self::PathBufClear
            | Self::PathBufReserve
            | Self::PathBufTryReserve
            | Self::PathBufReserveExact
            | Self::PathBufTryReserveExact
            | Self::PathBufShrinkToFit
            | Self::PathBufShrinkTo
            | Self::ComponentAsOsStr
            | Self::PrefixComponentKind
            | Self::PrefixComponentAsOsStr
            | Self::PrefixIsVerbatim
            | Self::ComponentsAsPath
            | Self::IterAsPath
            | Self::IsSeparator => None,
        }
    }
}
