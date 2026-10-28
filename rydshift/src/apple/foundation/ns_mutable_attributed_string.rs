// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSMutableAttributedString`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSMutableAttributedString")
)]
pub struct NsMutableAttributedString {
    pub(crate) absent: Absent,
}

impl Clone for NsMutableAttributedString {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMutableAttributedString {
    /// The value as a `Foundation.NSAttributedString`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_attributed_string(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMutableAttributedString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableAttributedString> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMutableAttributedString) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMutableAttributedString {
    /// `Foundation.NSMutableAttributedString.replaceCharacters(in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceCharacters(in:with:)"))]
    pub fn replace_characters_in_with_str(&self, range: NsRange, str: &str) {
        let _ = (range, str);
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.mutableString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mutableString"))]
    pub fn mutable_string(&self) -> NsMutableString {
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.addAttribute(_:value:range:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addAttribute(_:value:range:)")
    )]
    pub fn add_attribute(&self, name: &NsAttributedStringKey, value: &NsObject, range: NsRange) {
        let _ = (name, value, range);
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.removeAttribute(_:range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAttribute(_:range:)"))]
    pub fn remove_attribute(&self, name: &NsAttributedStringKey, range: NsRange) {
        let _ = (name, range);
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.replaceCharacters(in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceCharacters(in:with:)"))]
    pub fn replace_characters_in_with_ns_attributed_string(
        &self,
        range: NsRange,
        attr_string: &NsAttributedString,
    ) {
        let _ = (range, attr_string);
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.insert(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insert(_:at:)"))]
    pub fn insert(&self, attr_string: &NsAttributedString, loc: isize) {
        let _ = (attr_string, loc);
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.append(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "append(_:)"))]
    pub fn append(&self, attr_string: &NsAttributedString) {
        let _ = attr_string;
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.deleteCharacters(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteCharacters(in:)"))]
    pub fn delete_characters(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.setAttributedString(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAttributedString(_:)"))]
    pub fn set_attributed_string(&self, attr_string: &NsAttributedString) {
        let _ = attr_string;
        match self.absent {}
    }

    /// `Foundation.NSMutableAttributedString.beginEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginEditing()"))]
    pub fn begin_editing(&self) {
        match self.absent {}
    }
}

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
