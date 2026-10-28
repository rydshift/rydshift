// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `AppKit.NSTextContentStorage.textStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textStorage"))]
    pub fn text_storage(&self) -> Option<NsTextStorage> {
        match self.absent {}
    }
}

impl NsTextContentStorage {
    /// Sets `AppKit.NSTextContentStorage.textStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textStorage", set))]
    pub fn set_text_storage(&self, value: Option<&NsTextStorage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextContentStorage.processEditing(for:edited:range:changeInLength:invalidatedRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "processEditing(for:edited:range:changeInLength:invalidatedRange:)"
        )
    )]
    pub fn process_editing(
        &self,
        text_storage: &NsTextStorage,
        edit_mask: &NsTextStorageEditActions,
        new_char_range: NsRange,
        delta: isize,
        invalidated_char_range: NsRange,
    ) {
        let _ = (
            text_storage,
            edit_mask,
            new_char_range,
            delta,
            invalidated_char_range,
        );
        match self.absent {}
    }

    /// `AppKit.NSTextContentStorage.performEditingTransaction(for:using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "performEditingTransaction(for:using:)",
            callback = "during"
        )
    )]
    pub fn perform_editing_transaction(
        &self,
        text_storage: &NsTextStorage,
        transaction: Box<dyn FnMut()>,
    ) {
        let _ = (text_storage, transaction);
        match self.absent {}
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
