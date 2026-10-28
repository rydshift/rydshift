// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AttributedString {
    /// `Foundation.AttributedString.characters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "characters"))]
    pub fn characters(&self) -> AttributedStringCharacterView {
        match self.absent {}
    }

    /// Sets `Foundation.AttributedString.characters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "characters", set))]
    pub fn set_characters(&mut self, value: &AttributedStringCharacterView) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.AttributedString.runs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "runs"))]
    pub fn runs(&self) -> AttributedStringRuns {
        match self.absent {}
    }

    /// `Foundation.AttributedString.unicodeScalars`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unicodeScalars"))]
    pub fn unicode_scalars(&self) -> AttributedStringUnicodeScalarView {
        match self.absent {}
    }

    /// Sets `Foundation.AttributedString.unicodeScalars`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unicodeScalars", set))]
    pub fn set_unicode_scalars(&mut self, value: &AttributedStringUnicodeScalarView) {
        let _ = value;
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

    /// `Foundation.AttributedString.init(localized:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(localized:options:)"))]
    pub fn with_localized_options(
        platform: Platform,
        resource: &LocalizedStringResource,
        options: &AttributedStringLocalizationOptions,
    ) -> AttributedString {
        let _ = (resource, options);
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
}

impl AttributedString {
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

/// `Foundation.AttributedString.AttributeInvalidationCondition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributedString.AttributeInvalidationCondition")
)]
pub struct AttributedStringAttributeInvalidationCondition {
    pub(crate) absent: Absent,
}

impl Clone for AttributedStringAttributeInvalidationCondition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributedStringAttributeInvalidationCondition {
    /// `Foundation.AttributedString.AttributeInvalidationCondition.textChanged`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "textChanged"))]
    pub fn text_changed(platform: Platform) -> AttributedStringAttributeInvalidationCondition {
        platform.never()
    }

    /// `Foundation.AttributedString.AttributeInvalidationCondition.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.AttributedString.AttributeMergePolicy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.AttributedString.AttributeMergePolicy")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AttributedStringAttributeMergePolicy {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keepNew"))]
    KeepNew,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keepCurrent"))]
    KeepCurrent,
}

/// `Foundation.AttributedString.CharacterView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributedString.CharacterView")
)]
pub struct AttributedStringCharacterView {
    pub(crate) absent: Absent,
}

impl Clone for AttributedStringCharacterView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
