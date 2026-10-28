// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.NSData.WritingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSData.WritingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDataWritingOptions(pub usize);

impl NsDataWritingOptions {
    /// `Foundation.NSData.WritingOptions.atomic`.
    pub const ATOMIC: NsDataWritingOptions = NsDataWritingOptions(1);

    /// `Foundation.NSData.WritingOptions.withoutOverwriting`.
    pub const WITHOUT_OVERWRITING: NsDataWritingOptions = NsDataWritingOptions(2);

    /// `Foundation.NSData.WritingOptions.noFileProtection`.
    pub const NO_FILE_PROTECTION: NsDataWritingOptions = NsDataWritingOptions(268435456);

    /// `Foundation.NSData.WritingOptions.completeFileProtection`.
    pub const COMPLETE_FILE_PROTECTION: NsDataWritingOptions = NsDataWritingOptions(536870912);

    /// `Foundation.NSData.WritingOptions.completeFileProtectionUnlessOpen`.
    pub const COMPLETE_FILE_PROTECTION_UNLESS_OPEN: NsDataWritingOptions =
        NsDataWritingOptions(805306368);

    /// `Foundation.NSData.WritingOptions.completeFileProtectionUntilFirstUserAuthentication`.
    pub const COMPLETE_FILE_PROTECTION_UNTIL_FIRST_USER_AUTHENTICATION: NsDataWritingOptions =
        NsDataWritingOptions(1073741824);

    /// `Foundation.NSData.WritingOptions.fileProtectionMask`.
    pub const FILE_PROTECTION_MASK: NsDataWritingOptions = NsDataWritingOptions(4026531840);
}

impl std::ops::BitOr for NsDataWritingOptions {
    type Output = NsDataWritingOptions;

    fn bitor(self, other: NsDataWritingOptions) -> NsDataWritingOptions {
        NsDataWritingOptions(self.0 | other.0)
    }
}

/// `Foundation.NSDate`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSDate"))]
pub struct NsDate {
    pub(crate) absent: Absent,
}

impl Clone for NsDate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDate {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDate> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDate) -> bool {
        let _ = other;
        match self.absent {}
    }
}
