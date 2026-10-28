// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSRegularExpression.MatchingFlags`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSRegularExpression.MatchingFlags", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsRegularExpressionMatchingFlags(pub usize);

impl NsRegularExpressionMatchingFlags {
    /// `Foundation.NSRegularExpression.MatchingFlags.progress`.
    pub const PROGRESS: NsRegularExpressionMatchingFlags = NsRegularExpressionMatchingFlags(1);

    /// `Foundation.NSRegularExpression.MatchingFlags.completed`.
    pub const COMPLETED: NsRegularExpressionMatchingFlags = NsRegularExpressionMatchingFlags(2);

    /// `Foundation.NSRegularExpression.MatchingFlags.hitEnd`.
    pub const HIT_END: NsRegularExpressionMatchingFlags = NsRegularExpressionMatchingFlags(4);

    /// `Foundation.NSRegularExpression.MatchingFlags.requiredEnd`.
    pub const REQUIRED_END: NsRegularExpressionMatchingFlags = NsRegularExpressionMatchingFlags(8);

    /// `Foundation.NSRegularExpression.MatchingFlags.internalError`.
    pub const INTERNAL_ERROR: NsRegularExpressionMatchingFlags =
        NsRegularExpressionMatchingFlags(16);
}

impl std::ops::BitOr for NsRegularExpressionMatchingFlags {
    type Output = NsRegularExpressionMatchingFlags;

    fn bitor(self, other: NsRegularExpressionMatchingFlags) -> NsRegularExpressionMatchingFlags {
        NsRegularExpressionMatchingFlags(self.0 | other.0)
    }
}

/// `Foundation.NSRegularExpression.MatchingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSRegularExpression.MatchingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsRegularExpressionMatchingOptions(pub usize);

impl NsRegularExpressionMatchingOptions {
    /// `Foundation.NSRegularExpression.MatchingOptions.reportProgress`.
    pub const REPORT_PROGRESS: NsRegularExpressionMatchingOptions =
        NsRegularExpressionMatchingOptions(1);

    /// `Foundation.NSRegularExpression.MatchingOptions.reportCompletion`.
    pub const REPORT_COMPLETION: NsRegularExpressionMatchingOptions =
        NsRegularExpressionMatchingOptions(2);

    /// `Foundation.NSRegularExpression.MatchingOptions.anchored`.
    pub const ANCHORED: NsRegularExpressionMatchingOptions = NsRegularExpressionMatchingOptions(4);

    /// `Foundation.NSRegularExpression.MatchingOptions.withTransparentBounds`.
    pub const WITH_TRANSPARENT_BOUNDS: NsRegularExpressionMatchingOptions =
        NsRegularExpressionMatchingOptions(8);

    /// `Foundation.NSRegularExpression.MatchingOptions.withoutAnchoringBounds`.
    pub const WITHOUT_ANCHORING_BOUNDS: NsRegularExpressionMatchingOptions =
        NsRegularExpressionMatchingOptions(16);
}

impl std::ops::BitOr for NsRegularExpressionMatchingOptions {
    type Output = NsRegularExpressionMatchingOptions;

    fn bitor(
        self,
        other: NsRegularExpressionMatchingOptions,
    ) -> NsRegularExpressionMatchingOptions {
        NsRegularExpressionMatchingOptions(self.0 | other.0)
    }
}

/// `Foundation.NSRegularExpression.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSRegularExpression.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsRegularExpressionOptions(pub usize);

impl NsRegularExpressionOptions {
    /// `Foundation.NSRegularExpression.Options.caseInsensitive`.
    pub const CASE_INSENSITIVE: NsRegularExpressionOptions = NsRegularExpressionOptions(1);

    /// `Foundation.NSRegularExpression.Options.allowCommentsAndWhitespace`.
    pub const ALLOW_COMMENTS_AND_WHITESPACE: NsRegularExpressionOptions =
        NsRegularExpressionOptions(2);

    /// `Foundation.NSRegularExpression.Options.ignoreMetacharacters`.
    pub const IGNORE_METACHARACTERS: NsRegularExpressionOptions = NsRegularExpressionOptions(4);

    /// `Foundation.NSRegularExpression.Options.dotMatchesLineSeparators`.
    pub const DOT_MATCHES_LINE_SEPARATORS: NsRegularExpressionOptions =
        NsRegularExpressionOptions(8);

    /// `Foundation.NSRegularExpression.Options.anchorsMatchLines`.
    pub const ANCHORS_MATCH_LINES: NsRegularExpressionOptions = NsRegularExpressionOptions(16);

    /// `Foundation.NSRegularExpression.Options.useUnixLineSeparators`.
    pub const USE_UNIX_LINE_SEPARATORS: NsRegularExpressionOptions = NsRegularExpressionOptions(32);

    /// `Foundation.NSRegularExpression.Options.useUnicodeWordBoundaries`.
    pub const USE_UNICODE_WORD_BOUNDARIES: NsRegularExpressionOptions =
        NsRegularExpressionOptions(64);
}

impl std::ops::BitOr for NsRegularExpressionOptions {
    type Output = NsRegularExpressionOptions;

    fn bitor(self, other: NsRegularExpressionOptions) -> NsRegularExpressionOptions {
        NsRegularExpressionOptions(self.0 | other.0)
    }
}

/// `Foundation.NSRelativeSpecifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSRelativeSpecifier",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsRelativeSpecifier {
    pub(crate) absent: Absent,
}

impl Clone for NsRelativeSpecifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsRelativeSpecifier {
    /// The value as a `Foundation.NSScriptObjectSpecifier`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_script_object_specifier(&self) -> NsScriptObjectSpecifier {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSRelativeSpecifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsRelativeSpecifier> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsRelativeSpecifier) -> bool {
        let _ = other;
        match self.absent {}
    }
}
