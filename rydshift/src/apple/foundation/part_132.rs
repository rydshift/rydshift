// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsData {
    /// `Foundation.NSData.base64EncodedString(options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "base64EncodedString(options:)")
    )]
    pub fn base64_encoded_string(&self, options: NsDataBase64EncodingOptions) -> String {
        let _ = options;
        match self.absent {}
    }

    /// `Foundation.NSData.init(base64Encoded:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(base64Encoded:options:)"))]
    pub fn with_base64_encoded_options_u8(
        platform: Platform,
        base_64_data: &[u8],
        options: NsDataBase64DecodingOptions,
    ) -> Option<NsData> {
        let _ = (base_64_data, options);
        platform.never()
    }

    /// `Foundation.NSData.base64EncodedData(options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "base64EncodedData(options:)"))]
    pub fn base64_encoded_data(&self, options: NsDataBase64EncodingOptions) -> Vec<u8> {
        let _ = options;
        match self.absent {}
    }

    /// `Foundation.NSData.decompressed(using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "decompressed(using:)", throws)
    )]
    pub fn decompressed(&self, algorithm: NsDataCompressionAlgorithm) -> Result<NsData, Error> {
        let _ = algorithm;
        match self.absent {}
    }

    /// `Foundation.NSData.compressed(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compressed(using:)", throws))]
    pub fn compressed(&self, algorithm: NsDataCompressionAlgorithm) -> Result<NsData, Error> {
        let _ = algorithm;
        match self.absent {}
    }

    /// `Foundation.NSData.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsData {
        platform.never()
    }

    /// `Foundation.NSData.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSData.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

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
