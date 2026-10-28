// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSColor`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSColor"))]
pub struct NsColor {
    pub(crate) absent: Absent,
}

impl Clone for NsColor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsColor {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsColor> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsColor) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsColor {
    /// `AppKit.NSColor.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsColor> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSColor.init(srgbRed:green:blue:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(srgbRed:green:blue:alpha:)")
    )]
    pub fn with_srgb_red_green_blue_alpha(
        platform: Platform,
        red: f64,
        green: f64,
        blue: f64,
        alpha: f64,
    ) -> NsColor {
        let _ = (red, green, blue, alpha);
        platform.never()
    }

    /// `AppKit.NSColor.init(genericGamma22White:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(genericGamma22White:alpha:)")
    )]
    pub fn with_generic_gamma22_white_alpha(platform: Platform, white: f64, alpha: f64) -> NsColor {
        let _ = (white, alpha);
        platform.never()
    }

    /// `AppKit.NSColor.init(displayP3Red:green:blue:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(displayP3Red:green:blue:alpha:)")
    )]
    pub fn with_display_p3_red_green_blue_alpha(
        platform: Platform,
        red: f64,
        green: f64,
        blue: f64,
        alpha: f64,
    ) -> NsColor {
        let _ = (red, green, blue, alpha);
        platform.never()
    }

    /// `AppKit.NSColor.init(white:alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(white:alpha:)"))]
    pub fn with_white_alpha(platform: Platform, white: f64, alpha: f64) -> NsColor {
        let _ = (white, alpha);
        platform.never()
    }

    /// `AppKit.NSColor.init(red:green:blue:alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(red:green:blue:alpha:)"))]
    pub fn with_red_green_blue_alpha(
        platform: Platform,
        red: f64,
        green: f64,
        blue: f64,
        alpha: f64,
    ) -> NsColor {
        let _ = (red, green, blue, alpha);
        platform.never()
    }

    /// `AppKit.NSColor.init(hue:saturation:brightness:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(hue:saturation:brightness:alpha:)")
    )]
    pub fn with_hue_saturation_brightness_alpha(
        platform: Platform,
        hue: f64,
        saturation: f64,
        brightness: f64,
        alpha: f64,
    ) -> NsColor {
        let _ = (hue, saturation, brightness, alpha);
        platform.never()
    }

    /// `AppKit.NSColor.init(colorSpace:hue:saturation:brightness:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(colorSpace:hue:saturation:brightness:alpha:)")
    )]
    pub fn with_color_space_hue_saturation_brightness_alpha(
        platform: Platform,
        space: &NsColorSpace,
        hue: f64,
        saturation: f64,
        brightness: f64,
        alpha: f64,
    ) -> NsColor {
        let _ = (space, hue, saturation, brightness, alpha);
        platform.never()
    }

    /// `AppKit.NSColor.init(deviceWhite:alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(deviceWhite:alpha:)"))]
    pub fn with_device_white_alpha(platform: Platform, white: f64, alpha: f64) -> NsColor {
        let _ = (white, alpha);
        platform.never()
    }
}
