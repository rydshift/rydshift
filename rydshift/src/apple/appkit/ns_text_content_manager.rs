// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTextContentManager`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextContentManager"))]
pub struct NsTextContentManager {
    pub(crate) absent: Absent,
}

impl Clone for NsTextContentManager {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextContentManager {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextContentManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextContentManager> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextContentManager) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextContentManager {
    /// `AppKit.NSTextContentManager.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextContentManager {
        platform.never()
    }

    /// `AppKit.NSTextContentManager.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextContentManager> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSTextContentManager.textLayoutManagers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLayoutManagers"))]
    pub fn text_layout_managers(&self) -> Vec<NsTextLayoutManager> {
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.addTextLayoutManager(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addTextLayoutManager(_:)"))]
    pub fn add_text_layout_manager(&self, text_layout_manager: &NsTextLayoutManager) {
        let _ = text_layout_manager;
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.removeTextLayoutManager(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeTextLayoutManager(_:)"))]
    pub fn remove_text_layout_manager(&self, text_layout_manager: &NsTextLayoutManager) {
        let _ = text_layout_manager;
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.primaryTextLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryTextLayoutManager"))]
    pub fn primary_text_layout_manager(&self) -> Option<NsTextLayoutManager> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextContentManager.primaryTextLayoutManager`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "primaryTextLayoutManager", set)
    )]
    pub fn set_primary_text_layout_manager(&self, value: Option<&NsTextLayoutManager>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.textElements(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textElements(for:)"))]
    pub fn text_elements(&self, range: &NsTextRange) -> Vec<NsTextElement> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.hasEditingTransaction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasEditingTransaction"))]
    pub fn has_editing_transaction(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTextContentManager.performEditingTransaction(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "performEditingTransaction(_:)", callback = "during")
    )]
    pub fn perform_editing_transaction(&self, transaction: Box<dyn FnMut()>) {
        let _ = transaction;
        match self.absent {}
    }
}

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
