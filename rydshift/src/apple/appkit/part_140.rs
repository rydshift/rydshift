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
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSColorSpace.Model"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsColorSpaceModel(pub isize);

impl NsColorSpaceModel {
    /// `AppKit.NSColorSpace.Model.unknown`.
    pub const UNKNOWN: NsColorSpaceModel = NsColorSpaceModel(-1);

    /// `AppKit.NSColorSpace.Model.gray`.
    pub const GRAY: NsColorSpaceModel = NsColorSpaceModel(0);

    /// `AppKit.NSColorSpace.Model.rgb`.
    pub const RGB: NsColorSpaceModel = NsColorSpaceModel(1);

    /// `AppKit.NSColorSpace.Model.cmyk`.
    pub const CMYK: NsColorSpaceModel = NsColorSpaceModel(2);

    /// `AppKit.NSColorSpace.Model.lab`.
    pub const LAB: NsColorSpaceModel = NsColorSpaceModel(3);

    /// `AppKit.NSColorSpace.Model.deviceN`.
    pub const DEVICE_N: NsColorSpaceModel = NsColorSpaceModel(4);

    /// `AppKit.NSColorSpace.Model.indexed`.
    pub const INDEXED: NsColorSpaceModel = NsColorSpaceModel(5);

    /// `AppKit.NSColorSpace.Model.patterned`.
    pub const PATTERNED: NsColorSpaceModel = NsColorSpaceModel(6);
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
