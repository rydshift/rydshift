// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextContentManager {
    /// `UIKit.NSTextContentManager.recordEditAction(in:newTextRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "recordEditAction(in:newTextRange:)")
    )]
    pub fn record_edit_action(
        &self,
        original_text_range: &NsTextRange,
        new_text_range: &NsTextRange,
    ) {
        let _ = (original_text_range, new_text_range);
        match self.absent {}
    }

    /// `UIKit.NSTextContentManager.automaticallySynchronizesTextLayoutManagers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallySynchronizesTextLayoutManagers")
    )]
    pub fn automatically_synchronizes_text_layout_managers(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextContentManager.automaticallySynchronizesTextLayoutManagers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallySynchronizesTextLayoutManagers", set)
    )]
    pub fn set_automatically_synchronizes_text_layout_managers(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextContentManager.automaticallySynchronizesToBackingStore`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallySynchronizesToBackingStore")
    )]
    pub fn automatically_synchronizes_to_backing_store(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextContentManager.automaticallySynchronizesToBackingStore`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallySynchronizesToBackingStore", set)
    )]
    pub fn set_automatically_synchronizes_to_backing_store(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.NSTextContentManager.EnumerationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.NSTextContentManager.EnumerationOptions")
)]
pub struct NsTextContentManagerEnumerationOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsTextContentManagerEnumerationOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextContentManagerEnumerationOptions {
    /// `UIKit.NSTextContentManager.EnumerationOptions.reverse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "reverse"))]
    pub fn reverse(platform: Platform) -> NsTextContentManagerEnumerationOptions {
        platform.never()
    }
}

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
}
