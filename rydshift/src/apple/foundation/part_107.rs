// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAttributedString {
    /// `Foundation.NSAttributedString.init(contentsOf:options:baseURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOf:options:baseURL:)", throws)
    )]
    pub fn with_contents_of_options_base_url(
        platform: Platform,
        url: &Url,
        options: &AttributedStringMarkdownParsingOptions,
        base_url: Option<&Url>,
    ) -> Result<NsAttributedString, Error> {
        let _ = (url, options, base_url);
        platform.never()
    }

    /// `Foundation.NSAttributedString.init(markdown:options:baseURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(markdown:options:baseURL:)", throws)
    )]
    pub fn with_markdown_options_base_url_u8(
        platform: Platform,
        markdown: &[u8],
        options: &AttributedStringMarkdownParsingOptions,
        base_url: Option<&Url>,
    ) -> Result<NsAttributedString, Error> {
        let _ = (markdown, options, base_url);
        platform.never()
    }

    /// `Foundation.NSAttributedString.init(markdown:options:baseURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(markdown:options:baseURL:)", throws)
    )]
    pub fn with_markdown_options_base_url_str(
        platform: Platform,
        markdown: &str,
        options: &AttributedStringMarkdownParsingOptions,
        base_url: Option<&Url>,
    ) -> Result<NsAttributedString, Error> {
        let _ = (markdown, options, base_url);
        platform.never()
    }

    /// `Foundation.NSAttributedString.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_attributed_string(
        platform: Platform,
        attr_str: &AttributedString,
    ) -> NsAttributedString {
        let _ = attr_str;
        platform.never()
    }

    /// `Foundation.NSAttributedString.string`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "string"))]
    pub fn string(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsAttributedString> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSAttributedString.length`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
    pub fn length(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.attributedSubstring(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "attributedSubstring(from:)"))]
    pub fn attributed_substring(&self, range: NsRange) -> NsAttributedString {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, other: &NsAttributedString) -> bool {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, str: &str) -> NsAttributedString {
        let _ = str;
        platform.never()
    }
}

impl NsAttributedString {
    /// `Foundation.NSAttributedString.init(attributedString:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(attributedString:)"))]
    pub fn with_attributed_string(
        platform: Platform,
        attr_str: &NsAttributedString,
    ) -> NsAttributedString {
        let _ = attr_str;
        platform.never()
    }

    /// `Foundation.NSAttributedString.inflecting()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "inflecting()"))]
    pub fn inflecting(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsAttributedString {
        platform.never()
    }
}

/// `Foundation.NSAttributedString.EnumerationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSAttributedString.EnumerationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsAttributedStringEnumerationOptions(pub usize);

impl NsAttributedStringEnumerationOptions {
    /// `Foundation.NSAttributedString.EnumerationOptions.reverse`.
    pub const REVERSE: NsAttributedStringEnumerationOptions =
        NsAttributedStringEnumerationOptions(2);

    /// `Foundation.NSAttributedString.EnumerationOptions.longestEffectiveRangeNotRequired`.
    pub const LONGEST_EFFECTIVE_RANGE_NOT_REQUIRED: NsAttributedStringEnumerationOptions =
        NsAttributedStringEnumerationOptions(1048576);
}

impl std::ops::BitOr for NsAttributedStringEnumerationOptions {
    type Output = NsAttributedStringEnumerationOptions;

    fn bitor(
        self,
        other: NsAttributedStringEnumerationOptions,
    ) -> NsAttributedStringEnumerationOptions {
        NsAttributedStringEnumerationOptions(self.0 | other.0)
    }
}

/// `Foundation.NSBackgroundActivityScheduler`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSBackgroundActivityScheduler",
        available = "macOS 15.0"
    )
)]
pub struct NsBackgroundActivityScheduler {
    absent: Absent,
}

impl Clone for NsBackgroundActivityScheduler {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsBackgroundActivityScheduler {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSBackgroundActivityScheduler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsBackgroundActivityScheduler> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsBackgroundActivityScheduler) -> bool {
        let _ = other;
        match self.absent {}
    }
}
