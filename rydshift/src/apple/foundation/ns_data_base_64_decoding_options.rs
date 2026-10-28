// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSData.Base64DecodingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSData.Base64DecodingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDataBase64DecodingOptions(pub usize);

impl NsDataBase64DecodingOptions {
    /// `Foundation.NSData.Base64DecodingOptions.ignoreUnknownCharacters`.
    pub const IGNORE_UNKNOWN_CHARACTERS: NsDataBase64DecodingOptions =
        NsDataBase64DecodingOptions(1);
}

impl std::ops::BitOr for NsDataBase64DecodingOptions {
    type Output = NsDataBase64DecodingOptions;

    fn bitor(self, other: NsDataBase64DecodingOptions) -> NsDataBase64DecodingOptions {
        NsDataBase64DecodingOptions(self.0 | other.0)
    }
}

/// `Foundation.NSData.Base64EncodingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSData.Base64EncodingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDataBase64EncodingOptions(pub usize);

impl NsDataBase64EncodingOptions {
    /// `Foundation.NSData.Base64EncodingOptions.base64URLAlphabet`.
    pub const BASE_64_URL_ALPHABET: NsDataBase64EncodingOptions = NsDataBase64EncodingOptions(64);

    /// `Foundation.NSData.Base64EncodingOptions.omitPaddingCharacter`.
    pub const OMIT_PADDING_CHARACTER: NsDataBase64EncodingOptions =
        NsDataBase64EncodingOptions(128);

    /// `Foundation.NSData.Base64EncodingOptions.lineLength64Characters`.
    pub const LINE_LENGTH_64_CHARACTERS: NsDataBase64EncodingOptions =
        NsDataBase64EncodingOptions(1);

    /// `Foundation.NSData.Base64EncodingOptions.lineLength76Characters`.
    pub const LINE_LENGTH_76_CHARACTERS: NsDataBase64EncodingOptions =
        NsDataBase64EncodingOptions(2);

    /// `Foundation.NSData.Base64EncodingOptions.endLineWithCarriageReturn`.
    pub const END_LINE_WITH_CARRIAGE_RETURN: NsDataBase64EncodingOptions =
        NsDataBase64EncodingOptions(16);

    /// `Foundation.NSData.Base64EncodingOptions.endLineWithLineFeed`.
    pub const END_LINE_WITH_LINE_FEED: NsDataBase64EncodingOptions =
        NsDataBase64EncodingOptions(32);
}

impl std::ops::BitOr for NsDataBase64EncodingOptions {
    type Output = NsDataBase64EncodingOptions;

    fn bitor(self, other: NsDataBase64EncodingOptions) -> NsDataBase64EncodingOptions {
        NsDataBase64EncodingOptions(self.0 | other.0)
    }
}

/// `Foundation.NSData.CompressionAlgorithm`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSData.CompressionAlgorithm")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDataCompressionAlgorithm(pub isize);

impl NsDataCompressionAlgorithm {
    /// `Foundation.NSData.CompressionAlgorithm.lzfse`.
    pub const LZFSE: NsDataCompressionAlgorithm = NsDataCompressionAlgorithm(0);

    /// `Foundation.NSData.CompressionAlgorithm.lz4`.
    pub const LZ_4: NsDataCompressionAlgorithm = NsDataCompressionAlgorithm(1);

    /// `Foundation.NSData.CompressionAlgorithm.lzma`.
    pub const LZMA: NsDataCompressionAlgorithm = NsDataCompressionAlgorithm(2);

    /// `Foundation.NSData.CompressionAlgorithm.zlib`.
    pub const ZLIB: NsDataCompressionAlgorithm = NsDataCompressionAlgorithm(3);
}

/// `Foundation.NSDataDetector`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSDataDetector"))]
pub struct NsDataDetector {
    pub(crate) absent: Absent,
}

impl Clone for NsDataDetector {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDataDetector {
    /// The value as a `Foundation.NSRegularExpression`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_regular_expression(&self) -> NsRegularExpression {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSDataDetector`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDataDetector> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDataDetector) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDataDetector {
    /// `Foundation.NSDataDetector.init(types:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(types:)", throws))]
    pub fn with_types(platform: Platform, checking_types: u64) -> Result<NsDataDetector, Error> {
        let _ = checking_types;
        platform.never()
    }

    /// `Foundation.NSDataDetector.checkingTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "checkingTypes"))]
    pub fn checking_types(&self) -> u64 {
        match self.absent {}
    }

    /// `Foundation.NSDataDetector.init(pattern:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(pattern:options:)", throws)
    )]
    pub fn with_pattern_options(
        platform: Platform,
        pattern: &str,
        options: NsRegularExpressionOptions,
    ) -> Result<NsDataDetector, Error> {
        let _ = (pattern, options);
        platform.never()
    }

    /// `Foundation.NSDataDetector.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsDataDetector> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSDataDetector.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDataDetector {
        platform.never()
    }
}

/// `Foundation.NSData.ReadingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSData.ReadingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDataReadingOptions(pub usize);

impl NsDataReadingOptions {
    /// `Foundation.NSData.ReadingOptions.mappedIfSafe`.
    pub const MAPPED_IF_SAFE: NsDataReadingOptions = NsDataReadingOptions(1);

    /// `Foundation.NSData.ReadingOptions.uncached`.
    pub const UNCACHED: NsDataReadingOptions = NsDataReadingOptions(2);

    /// `Foundation.NSData.ReadingOptions.alwaysMapped`.
    pub const ALWAYS_MAPPED: NsDataReadingOptions = NsDataReadingOptions(8);
}

impl std::ops::BitOr for NsDataReadingOptions {
    type Output = NsDataReadingOptions;

    fn bitor(self, other: NsDataReadingOptions) -> NsDataReadingOptions {
        NsDataReadingOptions(self.0 | other.0)
    }
}

/// `Foundation.NSData.SearchOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSData.SearchOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDataSearchOptions(pub usize);

impl NsDataSearchOptions {
    /// `Foundation.NSData.SearchOptions.backwards`.
    pub const BACKWARDS: NsDataSearchOptions = NsDataSearchOptions(1);

    /// `Foundation.NSData.SearchOptions.anchored`.
    pub const ANCHORED: NsDataSearchOptions = NsDataSearchOptions(2);
}

impl std::ops::BitOr for NsDataSearchOptions {
    type Output = NsDataSearchOptions;

    fn bitor(self, other: NsDataSearchOptions) -> NsDataSearchOptions {
        NsDataSearchOptions(self.0 | other.0)
    }
}
