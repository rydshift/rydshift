// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsColor {
    /// `AppKit.NSColor.green`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "green"))]
    pub fn green(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.blue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "blue"))]
    pub fn blue(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.cyan`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cyan"))]
    pub fn cyan(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.yellow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "yellow"))]
    pub fn yellow(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.magenta`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "magenta"))]
    pub fn magenta(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.orange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "orange"))]
    pub fn orange(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.purple`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "purple"))]
    pub fn purple(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.brown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "brown"))]
    pub fn brown(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.clear`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "clear"))]
    pub fn clear(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.labelColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "labelColor"))]
    pub fn label_color(platform: Platform) -> NsColor {
        platform.never()
    }
}
