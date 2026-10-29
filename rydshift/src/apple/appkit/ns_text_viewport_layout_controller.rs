// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTextViewportLayoutController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTextViewportLayoutController")
)]
pub struct NsTextViewportLayoutController {
    pub(crate) absent: Absent,
}

impl Clone for NsTextViewportLayoutController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextViewportLayoutController {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextViewportLayoutController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextViewportLayoutController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextViewportLayoutController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextViewportLayoutController {
    /// `AppKit.NSTextViewportLayoutController.init(textLayoutManager:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textLayoutManager:)"))]
    pub fn with_text_layout_manager(
        platform: Platform,
        text_layout_manager: &NsTextLayoutManager,
    ) -> NsTextViewportLayoutController {
        let _ = text_layout_manager;
        platform.never()
    }

    /// `AppKit.NSTextViewportLayoutController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsTextViewportLayoutControllerDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextViewportLayoutController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsTextViewportLayoutControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextViewportLayoutController.textLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLayoutManager"))]
    pub fn text_layout_manager(&self) -> Option<NsTextLayoutManager> {
        match self.absent {}
    }

    /// `AppKit.NSTextViewportLayoutController.viewportBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewportBounds"))]
    pub fn viewport_bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSTextViewportLayoutController.viewportRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewportRange"))]
    pub fn viewport_range(&self) -> Option<NsTextRange> {
        match self.absent {}
    }

    /// `AppKit.NSTextViewportLayoutController.layoutViewport()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "layoutViewport()"))]
    pub fn layout_viewport(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextViewportLayoutController.relocateViewport(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "relocateViewport(to:)"))]
    pub fn relocate_viewport(&self, text_location: &AnyNsTextLocation) -> f64 {
        let _ = text_location;
        match self.absent {}
    }

    /// `AppKit.NSTextViewportLayoutController.adjustViewport(byVerticalOffset:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "adjustViewport(byVerticalOffset:)")
    )]
    pub fn adjust_viewport(&self, vertical_offset: f64) {
        let _ = vertical_offset;
        match self.absent {}
    }
}

/// `any AppKit.NSTextViewportLayoutControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTextViewportLayoutControllerDelegate")
)]
pub struct AnyNsTextViewportLayoutControllerDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextViewportLayoutControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextViewportLayoutControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextViewportLayoutControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSTintConfiguration`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTintConfiguration"))]
pub struct NsTintConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for NsTintConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTintConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTintConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTintConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTintConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}
