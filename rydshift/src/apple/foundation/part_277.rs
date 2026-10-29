// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl StreamStatus {
    /// `Foundation.Stream.Status.notOpen`.
    pub const NOT_OPEN: StreamStatus = StreamStatus(0);

    /// `Foundation.Stream.Status.opening`.
    pub const OPENING: StreamStatus = StreamStatus(1);

    /// `Foundation.Stream.Status.open`.
    pub const OPEN: StreamStatus = StreamStatus(2);

    /// `Foundation.Stream.Status.reading`.
    pub const READING: StreamStatus = StreamStatus(3);

    /// `Foundation.Stream.Status.writing`.
    pub const WRITING: StreamStatus = StreamStatus(4);

    /// `Foundation.Stream.Status.atEnd`.
    pub const AT_END: StreamStatus = StreamStatus(5);

    /// `Foundation.Stream.Status.closed`.
    pub const CLOSED: StreamStatus = StreamStatus(6);

    /// `Foundation.Stream.Status.error`.
    pub const ERROR: StreamStatus = StreamStatus(7);
}

/// `Foundation.StringEncodingDetectionOptionsKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.StringEncodingDetectionOptionsKey")
)]
pub struct StringEncodingDetectionOptionsKey {
    pub(crate) absent: Absent,
}

impl Clone for StringEncodingDetectionOptionsKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl StringEncodingDetectionOptionsKey {
    /// `Foundation.StringEncodingDetectionOptionsKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> StringEncodingDetectionOptionsKey {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.StringEncodingDetectionOptionsKey.suggestedEncodingsKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "suggestedEncodingsKey")
    )]
    pub fn suggested_encodings_key(platform: Platform) -> StringEncodingDetectionOptionsKey {
        platform.never()
    }

    /// `Foundation.StringEncodingDetectionOptionsKey.disallowedEncodingsKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disallowedEncodingsKey")
    )]
    pub fn disallowed_encodings_key(platform: Platform) -> StringEncodingDetectionOptionsKey {
        platform.never()
    }

    /// `Foundation.StringEncodingDetectionOptionsKey.useOnlySuggestedEncodingsKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "useOnlySuggestedEncodingsKey")
    )]
    pub fn use_only_suggested_encodings_key(
        platform: Platform,
    ) -> StringEncodingDetectionOptionsKey {
        platform.never()
    }

    /// `Foundation.StringEncodingDetectionOptionsKey.allowLossyKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allowLossyKey"))]
    pub fn allow_lossy_key(platform: Platform) -> StringEncodingDetectionOptionsKey {
        platform.never()
    }

    /// `Foundation.StringEncodingDetectionOptionsKey.fromWindowsKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fromWindowsKey"))]
    pub fn from_windows_key(platform: Platform) -> StringEncodingDetectionOptionsKey {
        platform.never()
    }

    /// `Foundation.StringEncodingDetectionOptionsKey.lossySubstitutionKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "lossySubstitutionKey")
    )]
    pub fn lossy_substitution_key(platform: Platform) -> StringEncodingDetectionOptionsKey {
        platform.never()
    }

    /// `Foundation.StringEncodingDetectionOptionsKey.likelyLanguageKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "likelyLanguageKey"))]
    pub fn likely_language_key(platform: Platform) -> StringEncodingDetectionOptionsKey {
        platform.never()
    }
}

/// `Foundation.StringStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.StringStyle"))]
pub struct StringStyle {
    pub(crate) absent: Absent,
}

impl Clone for StringStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl StringStyle {
    /// `Foundation.StringStyle.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: &str) -> String {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.StringStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.StringTransform`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.StringTransform")
)]
pub struct StringTransform {
    pub(crate) absent: Absent,
}

impl Clone for StringTransform {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl StringTransform {
    /// `Foundation.StringTransform.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> StringTransform {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.StringTransform.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> StringTransform {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.StringTransform.latinToKatakana`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "latinToKatakana"))]
    pub fn latin_to_katakana(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.latinToHiragana`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "latinToHiragana"))]
    pub fn latin_to_hiragana(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.latinToHangul`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "latinToHangul"))]
    pub fn latin_to_hangul(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.latinToArabic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "latinToArabic"))]
    pub fn latin_to_arabic(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.latinToHebrew`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "latinToHebrew"))]
    pub fn latin_to_hebrew(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.latinToThai`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "latinToThai"))]
    pub fn latin_to_thai(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.latinToCyrillic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "latinToCyrillic"))]
    pub fn latin_to_cyrillic(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.latinToGreek`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "latinToGreek"))]
    pub fn latin_to_greek(platform: Platform) -> StringTransform {
        platform.never()
    }
}
