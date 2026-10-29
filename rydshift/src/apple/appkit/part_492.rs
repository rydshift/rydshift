// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsTitlebarAccessoryViewController {
    /// `AppKit.NSTitlebarAccessoryViewController.layoutAttribute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutAttribute"))]
    pub fn layout_attribute(&self) -> NsLayoutConstraintAttribute {
        match self.absent {}
    }

    /// Sets `AppKit.NSTitlebarAccessoryViewController.layoutAttribute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutAttribute", set))]
    pub fn set_layout_attribute(&self, value: NsLayoutConstraintAttribute) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTitlebarAccessoryViewController.fullScreenMinHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fullScreenMinHeight"))]
    pub fn full_screen_min_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTitlebarAccessoryViewController.fullScreenMinHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fullScreenMinHeight", set))]
    pub fn set_full_screen_min_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTitlebarAccessoryViewController.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTitlebarAccessoryViewController.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTitlebarAccessoryViewController.automaticallyAdjustsSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "automaticallyAdjustsSize"))]
    pub fn automatically_adjusts_size(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTitlebarAccessoryViewController.automaticallyAdjustsSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyAdjustsSize", set)
    )]
    pub fn set_automatically_adjusts_size(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTitlebarAccessoryViewController.viewWillAppear()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewWillAppear()"))]
    pub fn view_will_appear(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTitlebarAccessoryViewController.viewDidAppear()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidAppear()"))]
    pub fn view_did_appear(&self) {
        match self.absent {}
    }
}
