// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTextContentStorage`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextContentStorage"))]
pub struct NsTextContentStorage {
    pub(crate) absent: Absent,
}

impl Clone for NsTextContentStorage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextContentStorage {
    /// The value as a `AppKit.NSTextContentManager`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text_content_manager(&self) -> NsTextContentManager {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextContentStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextContentStorage> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextContentStorage) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextContentStorage {
    /// `AppKit.NSTextContentStorage.includesTextListMarkers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "includesTextListMarkers", available = "macOS 26.0")
    )]
    pub fn includes_text_list_markers(&self, since: SinceMacos26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `AppKit.NSTextContentStorage.includesTextListMarkers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "includesTextListMarkers", set, available = "macOS 26.0")
    )]
    pub fn set_includes_text_list_markers(&self, since: SinceMacos26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `AppKit.NSTextContentStorage.attributedString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedString"))]
    pub fn attributed_string(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextContentStorage.attributedString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedString", set))]
    pub fn set_attributed_string(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextContentStorage.attributedString(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "attributedString(for:)"))]
    pub fn attributed_string_for(
        &self,
        text_element: &NsTextElement,
    ) -> Option<NsAttributedString> {
        let _ = text_element;
        match self.absent {}
    }

    /// `AppKit.NSTextContentStorage.textElement(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textElement(for:)"))]
    pub fn text_element(&self, attributed_string: &NsAttributedString) -> Option<NsTextElement> {
        let _ = attributed_string;
        match self.absent {}
    }

    /// `AppKit.NSTextContentStorage.adjustedRange(from:forEditingTextSelection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "adjustedRange(from:forEditingTextSelection:)")
    )]
    pub fn adjusted_range(
        &self,
        text_range: &NsTextRange,
        for_editing_text_selection: bool,
    ) -> Option<NsTextRange> {
        let _ = (text_range, for_editing_text_selection);
        match self.absent {}
    }

    /// `AppKit.NSTextContentStorage.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextContentStorage {
        platform.never()
    }

    /// `AppKit.NSTextContentStorage.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextContentStorage> {
        let _ = coder;
        platform.never()
    }
}

/// `AppKit.NSTextContentType`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSTextContentType"))]
pub struct NsTextContentType {
    pub(crate) absent: Absent,
}

impl Clone for NsTextContentType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextContentType {
    /// `AppKit.NSTextContentType.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsTextContentType {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSTextContentType.username`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "username"))]
    pub fn username(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.password`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "password"))]
    pub fn password(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.oneTimeCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "oneTimeCode"))]
    pub fn one_time_code(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.newPassword`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "newPassword"))]
    pub fn new_password(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "name"))]
    pub fn name(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.namePrefix`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "namePrefix"))]
    pub fn name_prefix(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.givenName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "givenName"))]
    pub fn given_name(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.middleName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "middleName"))]
    pub fn middle_name(platform: Platform) -> NsTextContentType {
        platform.never()
    }

    /// `AppKit.NSTextContentType.familyName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "familyName"))]
    pub fn family_name(platform: Platform) -> NsTextContentType {
        platform.never()
    }
}
