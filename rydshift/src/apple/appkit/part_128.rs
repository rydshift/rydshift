// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsColorSpace {
    /// `AppKit.NSColorSpace.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsColorSpace> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSColorSpace.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsColorSpace {
        platform.never()
    }

    /// `AppKit.NSColorSpace.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSColorSpace.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSColorSpace.Model`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSColorSpace.Model"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsColorSpaceModel {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "gray"))]
    Gray,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rgb"))]
    Rgb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cmyk"))]
    Cmyk,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lab"))]
    Lab,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "deviceN"))]
    DeviceN,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "indexed"))]
    Indexed,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "patterned"))]
    Patterned,
}

/// `AppKit.NSColorSpaceName`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSColorSpaceName"))]
pub struct NsColorSpaceName {
    pub(crate) absent: Absent,
}

impl Clone for NsColorSpaceName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSColor.SystemEffect"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsColorSystemEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pressed"))]
    Pressed,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "deepPressed"))]
    DeepPressed,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "disabled"))]
    Disabled,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rollover"))]
    Rollover,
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
