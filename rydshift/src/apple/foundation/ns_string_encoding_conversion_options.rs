// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSString.EncodingConversionOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSString.EncodingConversionOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsStringEncodingConversionOptions(pub usize);

impl NsStringEncodingConversionOptions {
    /// `Foundation.NSString.EncodingConversionOptions.allowLossy`.
    pub const ALLOW_LOSSY: NsStringEncodingConversionOptions = NsStringEncodingConversionOptions(1);

    /// `Foundation.NSString.EncodingConversionOptions.externalRepresentation`.
    pub const EXTERNAL_REPRESENTATION: NsStringEncodingConversionOptions =
        NsStringEncodingConversionOptions(2);
}

impl std::ops::BitOr for NsStringEncodingConversionOptions {
    type Output = NsStringEncodingConversionOptions;

    fn bitor(self, other: NsStringEncodingConversionOptions) -> NsStringEncodingConversionOptions {
        NsStringEncodingConversionOptions(self.0 | other.0)
    }
}

/// `Foundation.NSString.EnumerationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSString.EnumerationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsStringEnumerationOptions(pub usize);

impl NsStringEnumerationOptions {
    /// `Foundation.NSString.EnumerationOptions.byLines`.
    pub const BY_LINES: NsStringEnumerationOptions = NsStringEnumerationOptions(0);

    /// `Foundation.NSString.EnumerationOptions.byParagraphs`.
    pub const BY_PARAGRAPHS: NsStringEnumerationOptions = NsStringEnumerationOptions(1);

    /// `Foundation.NSString.EnumerationOptions.byComposedCharacterSequences`.
    pub const BY_COMPOSED_CHARACTER_SEQUENCES: NsStringEnumerationOptions =
        NsStringEnumerationOptions(2);

    /// `Foundation.NSString.EnumerationOptions.byWords`.
    pub const BY_WORDS: NsStringEnumerationOptions = NsStringEnumerationOptions(3);

    /// `Foundation.NSString.EnumerationOptions.bySentences`.
    pub const BY_SENTENCES: NsStringEnumerationOptions = NsStringEnumerationOptions(4);

    /// `Foundation.NSString.EnumerationOptions.byCaretPositions`.
    pub const BY_CARET_POSITIONS: NsStringEnumerationOptions = NsStringEnumerationOptions(5);

    /// `Foundation.NSString.EnumerationOptions.byDeletionClusters`.
    pub const BY_DELETION_CLUSTERS: NsStringEnumerationOptions = NsStringEnumerationOptions(6);

    /// `Foundation.NSString.EnumerationOptions.reverse`.
    pub const REVERSE: NsStringEnumerationOptions = NsStringEnumerationOptions(256);

    /// `Foundation.NSString.EnumerationOptions.substringNotRequired`.
    pub const SUBSTRING_NOT_REQUIRED: NsStringEnumerationOptions = NsStringEnumerationOptions(512);

    /// `Foundation.NSString.EnumerationOptions.localized`.
    pub const LOCALIZED: NsStringEnumerationOptions = NsStringEnumerationOptions(1024);
}

impl std::ops::BitOr for NsStringEnumerationOptions {
    type Output = NsStringEnumerationOptions;

    fn bitor(self, other: NsStringEnumerationOptions) -> NsStringEnumerationOptions {
        NsStringEnumerationOptions(self.0 | other.0)
    }
}

/// `Foundation.NSSwappedDouble`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "Foundation.NSSwappedDouble"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSwappedDouble {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "v"))]
    pub v: u64,
}

impl NsSwappedDouble {
    /// `Foundation.NSSwappedDouble.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsSwappedDouble {
        platform.never()
    }

    /// `Foundation.NSSwappedDouble.init(v:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(v:)"))]
    pub fn with_v(platform: Platform, v: u64) -> NsSwappedDouble {
        let _ = v;
        platform.never()
    }
}

/// `Foundation.NSSwappedFloat`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "Foundation.NSSwappedFloat"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSwappedFloat {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "v"))]
    pub v: u32,
}

impl NsSwappedFloat {
    /// `Foundation.NSSwappedFloat.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsSwappedFloat {
        platform.never()
    }

    /// `Foundation.NSSwappedFloat.init(v:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(v:)"))]
    pub fn with_v(platform: Platform, v: u32) -> NsSwappedFloat {
        let _ = v;
        platform.never()
    }
}

/// `Foundation.NSTextCheckingKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSTextCheckingKey")
)]
pub struct NsTextCheckingKey {
    pub(crate) absent: Absent,
}

impl Clone for NsTextCheckingKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextCheckingKey {
    /// `Foundation.NSTextCheckingKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsTextCheckingKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsTextCheckingKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.jobTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "jobTitle"))]
    pub fn job_title(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.organization`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "organization"))]
    pub fn organization(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.street`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "street"))]
    pub fn street(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.city`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "city"))]
    pub fn city(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "state"))]
    pub fn state(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.zip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zip"))]
    pub fn zip(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }

    /// `Foundation.NSTextCheckingKey.country`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "country"))]
    pub fn country(platform: Platform) -> NsTextCheckingKey {
        platform.never()
    }
}
