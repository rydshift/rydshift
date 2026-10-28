// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsColor {
    /// `AppKit.NSColor.init(red:green:blue:alpha:exposure:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(red:green:blue:alpha:exposure:)",
            available = "macOS 26.0"
        )
    )]
    pub fn with_red_green_blue_alpha_exposure(
        platform: Platform,
        since: SinceMacos26_0,
        red: f64,
        green: f64,
        blue: f64,
        alpha: f64,
        exposure: f64,
    ) -> NsColor {
        let _ = (since, red, green, blue, alpha, exposure);
        platform.never()
    }

    /// `AppKit.NSColor.init(red:green:blue:alpha:linearExposure:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(red:green:blue:alpha:linearExposure:)",
            available = "macOS 26.0"
        )
    )]
    pub fn with_red_green_blue_alpha_linear_exposure(
        platform: Platform,
        since: SinceMacos26_0,
        red: f64,
        green: f64,
        blue: f64,
        alpha: f64,
        linear_exposure: f64,
    ) -> NsColor {
        let _ = (since, red, green, blue, alpha, linear_exposure);
        platform.never()
    }

    /// `AppKit.NSColor.applyingContentHeadroom(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "applyingContentHeadroom(_:)", available = "macOS 26.0")
    )]
    pub fn applying_content_headroom(
        &self,
        since: SinceMacos26_0,
        content_headroom: f64,
    ) -> NsColor {
        let _ = (since, content_headroom);
        match self.absent {}
    }

    /// `AppKit.NSColor.standardDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "standardDynamicRange", available = "macOS 26.0")
    )]
    pub fn standard_dynamic_range(&self, since: SinceMacos26_0) -> NsColor {
        let _ = since;
        match self.absent {}
    }

    /// `AppKit.NSColor.black`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "black"))]
    pub fn black(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.darkGray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "darkGray"))]
    pub fn dark_gray(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.lightGray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lightGray"))]
    pub fn light_gray(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.white`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "white"))]
    pub fn white(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.gray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gray"))]
    pub fn gray(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.red`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "red"))]
    pub fn red(platform: Platform) -> NsColor {
        platform.never()
    }
}
