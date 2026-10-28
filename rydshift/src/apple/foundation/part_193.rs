// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsRecursiveLock {
    /// `Foundation.NSRecursiveLock.try()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "try()"))]
    pub fn try_(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSRecursiveLock.lock(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lock(before:)"))]
    pub fn lock(&self, limit: &Date) -> bool {
        let _ = limit;
        match self.absent {}
    }

    /// `Foundation.NSRecursiveLock.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSRecursiveLock.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSRecursiveLock.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsRecursiveLock {
        platform.never()
    }
}

/// `Foundation.NSRegularExpression`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSRegularExpression")
)]
pub struct NsRegularExpression {
    pub(crate) absent: Absent,
}

impl Clone for NsRegularExpression {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsRegularExpression {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSRegularExpression`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsRegularExpression> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsRegularExpression) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsRegularExpression {
    /// `Foundation.NSRegularExpression.init(pattern:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(pattern:options:)", throws)
    )]
    pub fn with_pattern_options(
        platform: Platform,
        pattern: &str,
        options: NsRegularExpressionOptions,
    ) -> Result<NsRegularExpression, Error> {
        let _ = (pattern, options);
        platform.never()
    }

    /// `Foundation.NSRegularExpression.pattern`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pattern"))]
    pub fn pattern(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSRegularExpression.options`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "options"))]
    pub fn options(&self) -> NsRegularExpressionOptions {
        match self.absent {}
    }

    /// `Foundation.NSRegularExpression.numberOfCaptureGroups`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfCaptureGroups"))]
    pub fn number_of_capture_groups(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSRegularExpression.escapedPattern(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "escapedPattern(for:)"))]
    pub fn escaped_pattern(platform: Platform, string: &str) -> String {
        let _ = string;
        platform.never()
    }

    /// `Foundation.NSRegularExpression.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsRegularExpression> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSRegularExpression.matches(in:options:range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "matches(in:options:range:)"))]
    pub fn matches(
        &self,
        string: &str,
        options: NsRegularExpressionMatchingOptions,
        range: NsRange,
    ) -> Vec<NsTextCheckingResult> {
        let _ = (string, options, range);
        match self.absent {}
    }

    /// `Foundation.NSRegularExpression.numberOfMatches(in:options:range:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "numberOfMatches(in:options:range:)")
    )]
    pub fn number_of_matches(
        &self,
        string: &str,
        options: NsRegularExpressionMatchingOptions,
        range: NsRange,
    ) -> isize {
        let _ = (string, options, range);
        match self.absent {}
    }

    /// `Foundation.NSRegularExpression.firstMatch(in:options:range:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "firstMatch(in:options:range:)")
    )]
    pub fn first_match(
        &self,
        string: &str,
        options: NsRegularExpressionMatchingOptions,
        range: NsRange,
    ) -> Option<NsTextCheckingResult> {
        let _ = (string, options, range);
        match self.absent {}
    }

    /// `Foundation.NSRegularExpression.rangeOfFirstMatch(in:options:range:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rangeOfFirstMatch(in:options:range:)")
    )]
    pub fn range_of_first_match(
        &self,
        string: &str,
        options: NsRegularExpressionMatchingOptions,
        range: NsRange,
    ) -> NsRange {
        let _ = (string, options, range);
        match self.absent {}
    }
}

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
}
