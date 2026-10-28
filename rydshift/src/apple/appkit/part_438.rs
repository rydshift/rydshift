// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsTintConfiguration {
    /// `AppKit.NSTintConfiguration.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> NsTintConfiguration {
        platform.never()
    }

    /// `AppKit.NSTintConfiguration.monochrome`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "monochrome"))]
    pub fn monochrome(platform: Platform) -> NsTintConfiguration {
        platform.never()
    }

    /// `AppKit.NSTintConfiguration.init(preferredColor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(preferredColor:)"))]
    pub fn with_preferred_color(platform: Platform, color: &NsColor) -> NsTintConfiguration {
        let _ = color;
        platform.never()
    }

    /// `AppKit.NSTintConfiguration.init(fixedColor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(fixedColor:)"))]
    pub fn with_fixed_color(platform: Platform, color: &NsColor) -> NsTintConfiguration {
        let _ = color;
        platform.never()
    }

    /// `AppKit.NSTintConfiguration.baseTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseTintColor"))]
    pub fn base_tint_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// `AppKit.NSTintConfiguration.equivalentContentTintColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "equivalentContentTintColor")
    )]
    pub fn equivalent_content_tint_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// `AppKit.NSTintConfiguration.adaptsToUserAccentColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "adaptsToUserAccentColor"))]
    pub fn adapts_to_user_accent_color(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTintConfiguration.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTintConfiguration> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSTintConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTintConfiguration {
        platform.never()
    }

    /// `AppKit.NSTintConfiguration.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

impl NsTintConfiguration {
    /// `AppKit.NSTintConfiguration.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSTitlebarAccessoryViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTitlebarAccessoryViewController", main_actor)
)]
pub struct NsTitlebarAccessoryViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTitlebarAccessoryViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTitlebarAccessoryViewController {
    /// The value as a `AppKit.NSViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view_controller(&self) -> NsViewController {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTitlebarAccessoryViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTitlebarAccessoryViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTitlebarAccessoryViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
