// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.NSTextTab.OptionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.NSTextTab.OptionKey")
)]
pub struct NsTextTabOptionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsTextTabOptionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextTabOptionKey {
    /// `UIKit.NSTextTab.OptionKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsTextTabOptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSTextTab.OptionKey.columnTerminators`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "columnTerminators"))]
    pub fn column_terminators(platform: Platform) -> NsTextTabOptionKey {
        platform.never()
    }
}

/// `UIKit.NSTextViewportLayoutController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSTextViewportLayoutController")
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

    /// The value, where `object` is a `UIKit.NSTextViewportLayoutController`.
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
    /// `UIKit.NSTextViewportLayoutController.init(textLayoutManager:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textLayoutManager:)"))]
    pub fn with_text_layout_manager(
        platform: Platform,
        text_layout_manager: &NsTextLayoutManager,
    ) -> NsTextViewportLayoutController {
        let _ = text_layout_manager;
        platform.never()
    }

    /// `UIKit.NSTextViewportLayoutController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsTextViewportLayoutControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.NSTextViewportLayoutController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsTextViewportLayoutControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSTextViewportLayoutController.textLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLayoutManager"))]
    pub fn text_layout_manager(&self) -> Option<NsTextLayoutManager> {
        match self.absent {}
    }

    /// `UIKit.NSTextViewportLayoutController.viewportBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewportBounds"))]
    pub fn viewport_bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.NSTextViewportLayoutController.viewportRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewportRange"))]
    pub fn viewport_range(&self) -> Option<NsTextRange> {
        match self.absent {}
    }

    /// `UIKit.NSTextViewportLayoutController.layoutViewport()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "layoutViewport()"))]
    pub fn layout_viewport(&self) {
        match self.absent {}
    }

    /// `UIKit.NSTextViewportLayoutController.relocateViewport(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "relocateViewport(to:)"))]
    pub fn relocate_viewport(&self, text_location: &AnyNsTextLocation) -> f64 {
        let _ = text_location;
        match self.absent {}
    }

    /// `UIKit.NSTextViewportLayoutController.adjustViewport(byVerticalOffset:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "adjustViewport(byVerticalOffset:)")
    )]
    pub fn adjust_viewport(&self, vertical_offset: f64) {
        let _ = vertical_offset;
        match self.absent {}
    }

    /// `UIKit.NSTextViewportLayoutController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextViewportLayoutController {
        platform.never()
    }
}
