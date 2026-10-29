// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsColor {
    /// `AppKit.NSColor.init(deviceRed:green:blue:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(deviceRed:green:blue:alpha:)")
    )]
    pub fn with_device_red_green_blue_alpha(
        platform: Platform,
        red: f64,
        green: f64,
        blue: f64,
        alpha: f64,
    ) -> NsColor {
        let _ = (red, green, blue, alpha);
        platform.never()
    }

    /// `AppKit.NSColor.init(deviceHue:saturation:brightness:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(deviceHue:saturation:brightness:alpha:)")
    )]
    pub fn with_device_hue_saturation_brightness_alpha(
        platform: Platform,
        hue: f64,
        saturation: f64,
        brightness: f64,
        alpha: f64,
    ) -> NsColor {
        let _ = (hue, saturation, brightness, alpha);
        platform.never()
    }

    /// `AppKit.NSColor.init(deviceCyan:magenta:yellow:black:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(deviceCyan:magenta:yellow:black:alpha:)")
    )]
    pub fn with_device_cyan_magenta_yellow_black_alpha(
        platform: Platform,
        cyan: f64,
        magenta: f64,
        yellow: f64,
        black: f64,
        alpha: f64,
    ) -> NsColor {
        let _ = (cyan, magenta, yellow, black, alpha);
        platform.never()
    }

    /// `AppKit.NSColor.init(calibratedWhite:alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(calibratedWhite:alpha:)"))]
    pub fn with_calibrated_white_alpha(platform: Platform, white: f64, alpha: f64) -> NsColor {
        let _ = (white, alpha);
        platform.never()
    }

    /// `AppKit.NSColor.init(calibratedRed:green:blue:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(calibratedRed:green:blue:alpha:)")
    )]
    pub fn with_calibrated_red_green_blue_alpha(
        platform: Platform,
        red: f64,
        green: f64,
        blue: f64,
        alpha: f64,
    ) -> NsColor {
        let _ = (red, green, blue, alpha);
        platform.never()
    }

    /// `AppKit.NSColor.init(calibratedHue:saturation:brightness:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(calibratedHue:saturation:brightness:alpha:)")
    )]
    pub fn with_calibrated_hue_saturation_brightness_alpha(
        platform: Platform,
        hue: f64,
        saturation: f64,
        brightness: f64,
        alpha: f64,
    ) -> NsColor {
        let _ = (hue, saturation, brightness, alpha);
        platform.never()
    }

    /// `AppKit.NSColor.init(patternImage:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(patternImage:)"))]
    pub fn with_pattern_image(platform: Platform, image: &NsImage) -> NsColor {
        let _ = image;
        platform.never()
    }

    /// `AppKit.NSColor.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type"))]
    pub fn type_(&self) -> NsColorColorType {
        match self.absent {}
    }

    /// `AppKit.NSColor.usingType(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "usingType(_:)"))]
    pub fn using_type(&self, type_: NsColorColorType) -> Option<NsColor> {
        let _ = type_;
        match self.absent {}
    }

    /// `AppKit.NSColor.usingColorSpace(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "usingColorSpace(_:)"))]
    pub fn using_color_space(&self, space: &NsColorSpace) -> Option<NsColor> {
        let _ = space;
        match self.absent {}
    }
}
