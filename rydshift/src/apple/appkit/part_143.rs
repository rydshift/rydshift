// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsColorSpaceName {
    /// `AppKit.NSColorSpaceName.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsColorSpaceName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSColorSpaceName.calibratedWhite`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "calibratedWhite"))]
    pub fn calibrated_white(platform: Platform) -> NsColorSpaceName {
        platform.never()
    }

    /// `AppKit.NSColorSpaceName.calibratedRGB`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "calibratedRGB"))]
    pub fn calibrated_rgb(platform: Platform) -> NsColorSpaceName {
        platform.never()
    }

    /// `AppKit.NSColorSpaceName.deviceWhite`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "deviceWhite"))]
    pub fn device_white(platform: Platform) -> NsColorSpaceName {
        platform.never()
    }

    /// `AppKit.NSColorSpaceName.deviceRGB`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "deviceRGB"))]
    pub fn device_rgb(platform: Platform) -> NsColorSpaceName {
        platform.never()
    }

    /// `AppKit.NSColorSpaceName.deviceCMYK`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "deviceCMYK"))]
    pub fn device_cmyk(platform: Platform) -> NsColorSpaceName {
        platform.never()
    }

    /// `AppKit.NSColorSpaceName.named`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "named"))]
    pub fn named(platform: Platform) -> NsColorSpaceName {
        platform.never()
    }

    /// `AppKit.NSColorSpaceName.pattern`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pattern"))]
    pub fn pattern(platform: Platform) -> NsColorSpaceName {
        platform.never()
    }

    /// `AppKit.NSColorSpaceName.custom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "custom"))]
    pub fn custom(platform: Platform) -> NsColorSpaceName {
        platform.never()
    }

    /// `AppKit.NSColorSpaceName.numberOfColorComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfColorComponents"))]
    pub fn number_of_color_components(&self) -> isize {
        match self.absent {}
    }
}

/// `AppKit.NSColor.SystemEffect`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSColor.SystemEffect"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsColorSystemEffect(pub isize);

impl NsColorSystemEffect {
    /// `AppKit.NSColor.SystemEffect.none`.
    pub const NONE: NsColorSystemEffect = NsColorSystemEffect(0);

    /// `AppKit.NSColor.SystemEffect.pressed`.
    pub const PRESSED: NsColorSystemEffect = NsColorSystemEffect(1);

    /// `AppKit.NSColor.SystemEffect.deepPressed`.
    pub const DEEP_PRESSED: NsColorSystemEffect = NsColorSystemEffect(2);

    /// `AppKit.NSColor.SystemEffect.disabled`.
    pub const DISABLED: NsColorSystemEffect = NsColorSystemEffect(3);

    /// `AppKit.NSColor.SystemEffect.rollover`.
    pub const ROLLOVER: NsColorSystemEffect = NsColorSystemEffect(4);
}

/// `AppKit.NSColorWell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSColorWell", main_actor)
)]
pub struct NsColorWell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsColorWell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsColorWell {
    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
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

    /// The value, where `object` is a `AppKit.NSColorWell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsColorWell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsColorWell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsColorWell {
    /// `AppKit.NSColorWell.init(style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(style:)"))]
    pub fn with_style(main: MainThread, style: NsColorWellStyle) -> NsColorWell {
        let _ = style;
        main.never()
    }

    /// `AppKit.NSColorWell.deactivate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deactivate()"))]
    pub fn deactivate(&self) {
        match self.absent {}
    }

    /// `AppKit.NSColorWell.activate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "activate(_:)"))]
    pub fn activate(&self, exclusive: bool) {
        let _ = exclusive;
        match self.absent {}
    }

    /// `AppKit.NSColorWell.isActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isActive"))]
    pub fn is_active(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSColorWell.drawWell(inside:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawWell(inside:)"))]
    pub fn draw_well(&self, inside_rect: CgRect) {
        let _ = inside_rect;
        match self.absent {}
    }

    /// `AppKit.NSColorWell.takeColorFrom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "takeColorFrom(_:)"))]
    pub fn take_color_from(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSColorWell.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorWell.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSColorWell.colorWellStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorWellStyle"))]
    pub fn color_well_style(&self) -> NsColorWellStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorWell.colorWellStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorWellStyle", set))]
    pub fn set_color_well_style(&self, value: NsColorWellStyle) {
        let _ = value;
        match self.absent {}
    }
}
