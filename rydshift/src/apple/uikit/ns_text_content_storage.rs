// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.NSTextContentStorage`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextContentStorage"))]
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
    /// The value as a `UIKit.NSTextContentManager`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text_content_manager(&self) -> NsTextContentManager {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSTextContentStorage`.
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
    /// `UIKit.NSTextContentStorage.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsTextContentStorageDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextContentStorage.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsTextContentStorageDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextContentStorage.includesTextListMarkers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "includesTextListMarkers",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn includes_text_list_markers(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.NSTextContentStorage.includesTextListMarkers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "includesTextListMarkers",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_includes_text_list_markers(&self, since: SinceIos26_0Catalyst26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.NSTextContentStorage.attributedString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedString"))]
    pub fn attributed_string(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextContentStorage.attributedString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedString", set))]
    pub fn set_attributed_string(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextContentStorage.attributedString(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "attributedString(for:)"))]
    pub fn attributed_string_for(
        &self,
        text_element: &NsTextElement,
    ) -> Option<NsAttributedString> {
        let _ = text_element;
        match self.absent {}
    }

    /// `UIKit.NSTextContentStorage.textElement(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textElement(for:)"))]
    pub fn text_element(&self, attributed_string: &NsAttributedString) -> Option<NsTextElement> {
        let _ = attributed_string;
        match self.absent {}
    }

    /// `UIKit.NSTextContentStorage.location(_:offsetBy:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "location(_:offsetBy:)"))]
    pub fn location(
        &self,
        location: &AnyNsTextLocation,
        offset: isize,
    ) -> Option<AnyNsTextLocation> {
        let _ = (location, offset);
        match self.absent {}
    }

    /// `UIKit.NSTextContentStorage.offset(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "offset(from:to:)"))]
    pub fn offset(&self, from: &AnyNsTextLocation, to: &AnyNsTextLocation) -> isize {
        let _ = (from, to);
        match self.absent {}
    }
}

impl NsTextContentStorage {
    /// `UIKit.NSTextContentStorage.adjustedRange(from:forEditingTextSelection:)`.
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

    /// `UIKit.NSTextContentStorage.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextContentStorage {
        platform.never()
    }

    /// `UIKit.NSTextContentStorage.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextContentStorage> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.NSTextContentStorage.textStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textStorage"))]
    pub fn text_storage(&self) -> Option<NsTextStorage> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextContentStorage.textStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textStorage", set))]
    pub fn set_text_storage(&self, value: Option<&NsTextStorage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextContentStorage.processEditing(for:edited:range:changeInLength:invalidatedRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "processEditing(for:edited:range:changeInLength:invalidatedRange:)"
        )
    )]
    pub fn process_editing(
        &self,
        text_storage: &NsTextStorage,
        edit_mask: NsTextStorageEditActions,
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

    /// `UIKit.NSTextContentStorage.performEditingTransaction(for:using:)`.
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
