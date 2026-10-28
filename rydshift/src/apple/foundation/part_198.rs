// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsRegularExpression {
    /// `Foundation.NSRegularExpression.stringByReplacingMatches(in:options:range:withTemplate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "stringByReplacingMatches(in:options:range:withTemplate:)")
    )]
    pub fn string_by_replacing_matches(
        &self,
        string: &str,
        options: NsRegularExpressionMatchingOptions,
        range: NsRange,
        templ: &str,
    ) -> String {
        let _ = (string, options, range, templ);
        match self.absent {}
    }

    /// `Foundation.NSRegularExpression.replaceMatches(in:options:range:withTemplate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replaceMatches(in:options:range:withTemplate:)")
    )]
    pub fn replace_matches(
        &self,
        string: &NsMutableString,
        options: NsRegularExpressionMatchingOptions,
        range: NsRange,
        templ: &str,
    ) -> isize {
        let _ = (string, options, range, templ);
        match self.absent {}
    }

    /// `Foundation.NSRegularExpression.replacementString(for:in:offset:template:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replacementString(for:in:offset:template:)")
    )]
    pub fn replacement_string(
        &self,
        result: &NsTextCheckingResult,
        string: &str,
        offset: isize,
        templ: &str,
    ) -> String {
        let _ = (result, string, offset, templ);
        match self.absent {}
    }

    /// `Foundation.NSRegularExpression.escapedTemplate(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "escapedTemplate(for:)")
    )]
    pub fn escaped_template(platform: Platform, string: &str) -> String {
        let _ = string;
        platform.never()
    }

    /// `Foundation.NSRegularExpression.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsRegularExpression {
        platform.never()
    }

    /// `Foundation.NSRegularExpression.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSRegularExpression.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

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
