// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.NSTextCheckingResult`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSTextCheckingResult")
)]
pub struct NsTextCheckingResult {
    absent: Absent,
}

impl Clone for NsTextCheckingResult {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextCheckingResult {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSTextCheckingResult`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextCheckingResult> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextCheckingResult) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextCheckingResult {
    /// `Foundation.NSTextCheckingResult.resultType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resultType"))]
    pub fn result_type(&self) -> NsTextCheckingResultCheckingType {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.range`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "range"))]
    pub fn range(&self) -> NsRange {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextCheckingResult> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.orthography`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orthography"))]
    pub fn orthography(&self) -> Option<NsOrthography> {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.date`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "date"))]
    pub fn date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.timeZone`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timeZone"))]
    pub fn time_zone(&self) -> Option<TimeZone> {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.duration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.replacementString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "replacementString"))]
    pub fn replacement_string(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.alternativeStrings`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternativeStrings"))]
    pub fn alternative_strings(&self) -> Option<Vec<String>> {
        match self.absent {}
    }
}
