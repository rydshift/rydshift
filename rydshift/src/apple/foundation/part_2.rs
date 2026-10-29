// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AttributedString {
    /// `Foundation.AttributedString.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> AttributedString {
        platform.never()
    }

    /// `Foundation.AttributedString.init(_:attributes:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:attributes:)"))]
    pub fn with_attributes(
        platform: Platform,
        string: &str,
        attributes: &AttributeContainer,
    ) -> AttributedString {
        let _ = (string, attributes);
        platform.never()
    }

    /// `Foundation.AttributedString.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_attributed_substring(
        platform: Platform,
        substring: &AttributedSubstring,
    ) -> AttributedString {
        let _ = substring;
        platform.never()
    }

    /// `Foundation.AttributedString.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, value: &str) -> AttributedString {
        let _ = value;
        platform.never()
    }

    /// `Foundation.AttributedString.setAttributes(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAttributes(_:)"))]
    pub fn set_attributes(&mut self, attributes: &AttributeContainer) {
        let _ = attributes;
        match self.absent {}
    }

    /// `Foundation.AttributedString.replaceAttributes(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceAttributes(_:with:)"))]
    pub fn replace_attributes(
        &mut self,
        attributes: &AttributeContainer,
        others: &AttributeContainer,
    ) {
        let _ = (attributes, others);
        match self.absent {}
    }

    /// `Foundation.AttributedString.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.AttributedString.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_ns_attributed_string(
        platform: Platform,
        ns_str: &NsAttributedString,
    ) -> AttributedString {
        let _ = ns_str;
        platform.never()
    }

    /// `Foundation.AttributedString.init(localized:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(localized:)"))]
    pub fn with_localized(
        platform: Platform,
        resource: &LocalizedStringResource,
    ) -> AttributedString {
        let _ = resource;
        platform.never()
    }

    /// `Foundation.AttributedString.init(markdown:options:baseURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(markdown:options:baseURL:)", throws)
    )]
    pub fn with_markdown_options_base_url_str(
        platform: Platform,
        markdown: &str,
        options: &AttributedStringMarkdownParsingOptions,
        base_url: Option<&Url>,
    ) -> Result<AttributedString, Error> {
        let _ = (markdown, options, base_url);
        platform.never()
    }
}

impl AttributedString {
    /// `Foundation.AttributedString.init(markdown:options:baseURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(markdown:options:baseURL:)", throws)
    )]
    pub fn with_markdown_options_base_url_u8(
        platform: Platform,
        markdown: &[u8],
        options: &AttributedStringMarkdownParsingOptions,
        base_url: Option<&Url>,
    ) -> Result<AttributedString, Error> {
        let _ = (markdown, options, base_url);
        platform.never()
    }

    /// `Foundation.AttributedString.init(contentsOf:options:baseURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOf:options:baseURL:)", throws)
    )]
    pub fn with_contents_of_options_base_url(
        platform: Platform,
        url: &Url,
        options: &AttributedStringMarkdownParsingOptions,
        base_url: Option<&Url>,
    ) -> Result<AttributedString, Error> {
        let _ = (url, options, base_url);
        platform.never()
    }

    /// `Foundation.AttributedString.inflected()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "inflected()"))]
    pub fn inflected(&self) -> AttributedString {
        match self.absent {}
    }
}

/// `Foundation.AttributedString.MarkdownParsingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributedString.MarkdownParsingOptions")
)]
pub struct AttributedStringMarkdownParsingOptions {
    pub(crate) absent: Absent,
}

impl Clone for AttributedStringMarkdownParsingOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributedStringMarkdownParsingOptions {
    /// `Foundation.AttributedString.MarkdownParsingOptions.allowsExtendedAttributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsExtendedAttributes"))]
    pub fn allows_extended_attributes(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.AttributedString.MarkdownParsingOptions.allowsExtendedAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsExtendedAttributes", set)
    )]
    pub fn set_allows_extended_attributes(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.AttributedString.MarkdownParsingOptions.languageCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "languageCode"))]
    pub fn language_code(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.AttributedString.MarkdownParsingOptions.languageCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "languageCode", set))]
    pub fn set_language_code(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.AttributedString.MarkdownParsingOptions.appliesSourcePositionAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "appliesSourcePositionAttributes")
    )]
    pub fn applies_source_position_attributes(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.AttributedString.MarkdownParsingOptions.appliesSourcePositionAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "appliesSourcePositionAttributes", set)
    )]
    pub fn set_applies_source_position_attributes(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `Foundation.AttributedSubstring`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributedSubstring")
)]
pub struct AttributedSubstring {
    pub(crate) absent: Absent,
}

impl Clone for AttributedSubstring {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
