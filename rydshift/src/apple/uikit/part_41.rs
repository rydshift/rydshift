// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextStorage {
    /// `UIKit.NSTextStorage.ensureAttributesAreFixed(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "ensureAttributesAreFixed(in:)")
    )]
    pub fn ensure_attributes_are_fixed(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `UIKit.NSTextStorage.willProcessEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willProcessEditingNotification")
    )]
    pub fn will_process_editing_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.NSTextStorage.didProcessEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didProcessEditingNotification")
    )]
    pub fn did_process_editing_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.NSTextStorage.init(contentsOf:options:baseURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOf:options:baseURL:)", throws)
    )]
    pub fn with_contents_of_options_base_url(
        platform: Platform,
        url: &Url,
        options: &AttributedStringMarkdownParsingOptions,
        base_url: Option<&Url>,
    ) -> Result<NsTextStorage, Error> {
        let _ = (url, options, base_url);
        platform.never()
    }

    /// `UIKit.NSTextStorage.init(markdown:options:baseURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(markdown:options:baseURL:)", throws)
    )]
    pub fn with_markdown_options_base_url(
        platform: Platform,
        markdown: &[u8],
        options: &AttributedStringMarkdownParsingOptions,
        base_url: Option<&Url>,
    ) -> Result<NsTextStorage, Error> {
        let _ = (markdown, options, base_url);
        platform.never()
    }

    /// `UIKit.NSTextStorage.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_attributed_string(platform: Platform, attr_str: &AttributedString) -> NsTextStorage {
        let _ = attr_str;
        platform.never()
    }

    /// `UIKit.NSTextStorage.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextStorage> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSTextStorage.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, str: &str) -> NsTextStorage {
        let _ = str;
        platform.never()
    }

    /// `UIKit.NSTextStorage.init(attributedString:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(attributedString:)"))]
    pub fn with_attributed_string(
        platform: Platform,
        attr_str: &NsAttributedString,
    ) -> NsTextStorage {
        let _ = attr_str;
        platform.never()
    }

    /// `UIKit.NSTextStorage.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextStorage {
        platform.never()
    }
}

/// `UIKit.NSTextStorage.EditActions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.NSTextStorage.EditActions")
)]
pub struct NsTextStorageEditActions {
    pub(crate) absent: Absent,
}

impl Clone for NsTextStorageEditActions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextStorageEditActions {
    /// `UIKit.NSTextStorage.EditActions.editedAttributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "editedAttributes"))]
    pub fn edited_attributes(platform: Platform) -> NsTextStorageEditActions {
        platform.never()
    }

    /// `UIKit.NSTextStorage.EditActions.editedCharacters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "editedCharacters"))]
    pub fn edited_characters(platform: Platform) -> NsTextStorageEditActions {
        platform.never()
    }
}

/// `UIKit.NSTextTab`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextTab"))]
pub struct NsTextTab {
    pub(crate) absent: Absent,
}

impl Clone for NsTextTab {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextTab {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextTab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextTab> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextTab) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextTab {
    /// `UIKit.NSTextTab.columnTerminators(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "columnTerminators(for:)")
    )]
    pub fn column_terminators(platform: Platform, a_locale: Option<&Locale>) -> CharacterSet {
        let _ = a_locale;
        platform.never()
    }

    /// `UIKit.NSTextTab.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSTextTab.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextTab> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSTextTab.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }

    /// `UIKit.NSTextTab.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextTab {
        platform.never()
    }

    /// `UIKit.NSTextTab.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.NSTextTab.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}
