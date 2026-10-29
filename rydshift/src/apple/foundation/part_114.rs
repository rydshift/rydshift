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

    /// `Foundation.NSAttributedString.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSAttributedString.readableTypeIdentifiersForItemProvider`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "readableTypeIdentifiersForItemProvider")
    )]
    pub fn readable_type_identifiers_for_item_provider(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.NSAttributedString.object(withItemProviderData:typeIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "object(withItemProviderData:typeIdentifier:)",
            throws
        )
    )]
    pub fn object(
        platform: Platform,
        data: &[u8],
        type_identifier: &str,
    ) -> Result<NsAttributedString, Error> {
        let _ = (data, type_identifier);
        platform.never()
    }

    /// `Foundation.NSAttributedString.writableTypeIdentifiersForItemProvider`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "writableTypeIdentifiersForItemProvider")
    )]
    pub fn writable_type_identifiers_for_item_provider(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.NSAttributedString.itemProviderVisibilityForRepresentation(withTypeIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "itemProviderVisibilityForRepresentation(withTypeIdentifier:)"
        )
    )]
    pub fn item_provider_visibility_for_representation(
        platform: Platform,
        type_identifier: &str,
    ) -> NsItemProviderRepresentationVisibility {
        let _ = type_identifier;
        platform.never()
    }

    /// `Foundation.NSAttributedString.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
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

impl std::ops::BitOr for NsAttributedStringEnumerationOptions {
    type Output = NsAttributedStringEnumerationOptions;

    fn bitor(
        self,
        other: NsAttributedStringEnumerationOptions,
    ) -> NsAttributedStringEnumerationOptions {
        NsAttributedStringEnumerationOptions(self.0 | other.0)
    }
}

impl NsAttributedStringEnumerationOptions {
    /// `Foundation.NSAttributedString.EnumerationOptions.reverse`.
    pub const REVERSE: NsAttributedStringEnumerationOptions =
        NsAttributedStringEnumerationOptions(2);

    /// `Foundation.NSAttributedString.EnumerationOptions.longestEffectiveRangeNotRequired`.
    pub const LONGEST_EFFECTIVE_RANGE_NOT_REQUIRED: NsAttributedStringEnumerationOptions =
        NsAttributedStringEnumerationOptions(1048576);
}
