// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextContentManager {
    /// `AppKit.NSTextContentManager.recordEditAction(in:newTextRange:)`.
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

    /// `AppKit.NSTextContentManager.automaticallySynchronizesTextLayoutManagers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallySynchronizesTextLayoutManagers")
    )]
    pub fn automatically_synchronizes_text_layout_managers(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextContentManager.automaticallySynchronizesTextLayoutManagers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallySynchronizesTextLayoutManagers", set)
    )]
    pub fn set_automatically_synchronizes_text_layout_managers(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.automaticallySynchronizesToBackingStore`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallySynchronizesToBackingStore")
    )]
    pub fn automatically_synchronizes_to_backing_store(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextContentManager.automaticallySynchronizesToBackingStore`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallySynchronizesToBackingStore", set)
    )]
    pub fn set_automatically_synchronizes_to_backing_store(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.documentRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentRange"))]
    pub fn document_range(&self) -> NsTextRange {
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.replaceContents(in:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceContents(in:with:)"))]
    pub fn replace_contents(&self, range: &NsTextRange, text_elements: Option<&[&NsTextElement]>) {
        let _ = (range, text_elements);
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.adjustedRange(from:forEditingTextSelection:)`.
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

    /// `AppKit.NSTextContentManager.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSTextContentManager.EnumerationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSTextContentManager.EnumerationOptions")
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
    /// `AppKit.NSTextContentManager.EnumerationOptions.reverse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "reverse"))]
    pub fn reverse(platform: Platform) -> NsTextContentManagerEnumerationOptions {
        platform.never()
    }
}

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
