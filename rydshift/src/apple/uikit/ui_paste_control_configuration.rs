// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPasteControl.Configuration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPasteControl.Configuration", main_actor)
)]
pub struct UiPasteControlConfiguration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPasteControlConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPasteControlConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPasteControl.Configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPasteControlConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPasteControlConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPasteControlConfiguration {
    /// `UIKit.UIPasteControl.Configuration.cornerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerStyle"))]
    pub fn corner_style(&self) -> UiButtonConfigurationCornerStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteControl.Configuration.cornerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerStyle", set))]
    pub fn set_corner_style(&self, value: UiButtonConfigurationCornerStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPasteControl.Configuration.displayMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayMode"))]
    pub fn display_mode(&self) -> UiPasteControlDisplayMode {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteControl.Configuration.displayMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayMode", set))]
    pub fn set_display_mode(&self, value: UiPasteControlDisplayMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPasteControl.Configuration.cornerRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerRadius"))]
    pub fn corner_radius(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteControl.Configuration.cornerRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerRadius", set))]
    pub fn set_corner_radius(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPasteControl.Configuration.imagePlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imagePlacement"))]
    pub fn image_placement(&self) -> NsDirectionalRectEdge {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteControl.Configuration.imagePlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imagePlacement", set))]
    pub fn set_image_placement(&self, value: NsDirectionalRectEdge) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPasteControl.Configuration.baseForegroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseForegroundColor"))]
    pub fn base_foreground_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteControl.Configuration.baseForegroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseForegroundColor", set))]
    pub fn set_base_foreground_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiPasteControlConfiguration {
    /// `UIKit.UIPasteControl.Configuration.baseBackgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseBackgroundColor"))]
    pub fn base_background_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteControl.Configuration.baseBackgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseBackgroundColor", set))]
    pub fn set_base_background_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPasteControl.Configuration.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiPasteControlConfiguration> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIPasteControl.Configuration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPasteControlConfiguration {
        main.never()
    }

    /// `UIKit.UIPasteControl.Configuration.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIPasteControl.Configuration.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}

/// `UIKit.UIPasteControl.DisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIPasteControl.DisplayMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPasteControlDisplayMode(pub usize);

impl UiPasteControlDisplayMode {
    /// `UIKit.UIPasteControl.DisplayMode.iconAndLabel`.
    pub const ICON_AND_LABEL: UiPasteControlDisplayMode = UiPasteControlDisplayMode(0);

    /// `UIKit.UIPasteControl.DisplayMode.iconOnly`.
    pub const ICON_ONLY: UiPasteControlDisplayMode = UiPasteControlDisplayMode(1);

    /// `UIKit.UIPasteControl.DisplayMode.labelOnly`.
    pub const LABEL_ONLY: UiPasteControlDisplayMode = UiPasteControlDisplayMode(2);

    /// `UIKit.UIPasteControl.DisplayMode.arrowAndLabel`.
    pub const ARROW_AND_LABEL: UiPasteControlDisplayMode = UiPasteControlDisplayMode(3);
}

/// `UIKit.UIPasteboard`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIPasteboard"))]
pub struct UiPasteboard {
    pub(crate) absent: Absent,
}

impl Clone for UiPasteboard {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPasteboard {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPasteboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPasteboard> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPasteboard) -> bool {
        let _ = other;
        match self.absent {}
    }
}
