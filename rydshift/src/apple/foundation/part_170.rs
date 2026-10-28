// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMutableAttributedString {
    /// `Foundation.NSMutableAttributedString.endEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endEditing()"))]
    pub fn end_editing(&self) {
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.init(contentsOf:options:baseURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOf:options:baseURL:)", throws)
    )]
    pub fn with_contents_of_options_base_url(
        platform: Platform,
        url: &Url,
        options: &AttributedStringMarkdownParsingOptions,
        base_url: Option<&Url>,
    ) -> Result<NsMutableAttributedString, Error> {
        let _ = (url, options, base_url);
        platform.never()
    }

    /// `Foundation.NSMutableAttributedString.init(markdown:options:baseURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(markdown:options:baseURL:)", throws)
    )]
    pub fn with_markdown_options_base_url(
        platform: Platform,
        markdown: &[u8],
        options: &AttributedStringMarkdownParsingOptions,
        base_url: Option<&Url>,
    ) -> Result<NsMutableAttributedString, Error> {
        let _ = (markdown, options, base_url);
        platform.never()
    }

    /// `Foundation.NSMutableAttributedString.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_attributed_string(
        platform: Platform,
        attr_str: &AttributedString,
    ) -> NsMutableAttributedString {
        let _ = attr_str;
        platform.never()
    }

    /// `Foundation.NSMutableAttributedString.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsMutableAttributedString> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSMutableAttributedString.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, str: &str) -> NsMutableAttributedString {
        let _ = str;
        platform.never()
    }

    /// `Foundation.NSMutableAttributedString.init(attributedString:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(attributedString:)"))]
    pub fn with_attributed_string(
        platform: Platform,
        attr_str: &NsAttributedString,
    ) -> NsMutableAttributedString {
        let _ = attr_str;
        platform.never()
    }

    /// `Foundation.NSMutableAttributedString.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMutableAttributedString {
        platform.never()
    }
}

/// `Foundation.NSMutableCharacterSet`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSMutableCharacterSet")
)]
pub struct NsMutableCharacterSet {
    pub(crate) absent: Absent,
}

impl Clone for NsMutableCharacterSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMutableCharacterSet {
    /// The value as a `Foundation.NSCharacterSet`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_character_set(&self) -> NsCharacterSet {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMutableCharacterSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableCharacterSet> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMutableCharacterSet) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMutableCharacterSet {
    /// `Foundation.NSMutableCharacterSet.addCharacters(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addCharacters(in:)"))]
    pub fn add_characters_in_ns_range(&self, a_range: NsRange) {
        let _ = a_range;
        match self.absent {}
    }

    /// `Foundation.NSMutableCharacterSet.removeCharacters(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeCharacters(in:)"))]
    pub fn remove_characters_in_ns_range(&self, a_range: NsRange) {
        let _ = a_range;
        match self.absent {}
    }

    /// `Foundation.NSMutableCharacterSet.addCharacters(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addCharacters(in:)"))]
    pub fn add_characters_in_str(&self, a_string: &str) {
        let _ = a_string;
        match self.absent {}
    }

    /// `Foundation.NSMutableCharacterSet.removeCharacters(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeCharacters(in:)"))]
    pub fn remove_characters_in_str(&self, a_string: &str) {
        let _ = a_string;
        match self.absent {}
    }

    /// `Foundation.NSMutableCharacterSet.formUnion(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formUnion(with:)"))]
    pub fn form_union(&self, other_set: &CharacterSet) {
        let _ = other_set;
        match self.absent {}
    }

    /// `Foundation.NSMutableCharacterSet.formIntersection(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formIntersection(with:)"))]
    pub fn form_intersection(&self, other_set: &CharacterSet) {
        let _ = other_set;
        match self.absent {}
    }

    /// `Foundation.NSMutableCharacterSet.invert()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invert()"))]
    pub fn invert(&self) {
        match self.absent {}
    }

    /// `Foundation.NSMutableCharacterSet.control()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "control()"))]
    pub fn control(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.whitespace()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "whitespace()"))]
    pub fn whitespace(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.whitespaceAndNewline()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "whitespaceAndNewline()")
    )]
    pub fn whitespace_and_newline(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }
}
