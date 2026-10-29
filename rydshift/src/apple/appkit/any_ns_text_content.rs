// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSTextContent`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSTextContent"))]
pub struct AnyNsTextContent {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextContent {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextContent) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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

    /// `AppKit.NSTextContentManager.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsTextContentManagerDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextContentManager.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsTextContentManagerDelegate>) {
        let _ = value;
        match self.absent {}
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
}
