// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Color {
    /// `SwiftUI.Color.accentColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "accentColor"))]
    pub fn accent_color(platform: Platform) -> Color {
        platform.never()
    }

    /// `SwiftUI.Color.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, resolved: &ColorResolved) -> Color {
        let _ = resolved;
        platform.never()
    }

    /// `SwiftUI.Color.init(_:red:green:blue:opacity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:red:green:blue:opacity:)")
    )]
    pub fn with_red_green_blue_opacity(
        platform: Platform,
        color_space: ColorRgbColorSpace,
        red: f64,
        green: f64,
        blue: f64,
        opacity: f64,
    ) -> Color {
        let _ = (color_space, red, green, blue, opacity);
        platform.never()
    }

    /// `SwiftUI.Color.init(_:white:opacity:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:white:opacity:)"))]
    pub fn with_white_opacity(
        platform: Platform,
        color_space: ColorRgbColorSpace,
        white: f64,
        opacity: f64,
    ) -> Color {
        let _ = (color_space, white, opacity);
        platform.never()
    }

    /// `SwiftUI.Color.init(hue:saturation:brightness:opacity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(hue:saturation:brightness:opacity:)")
    )]
    pub fn with_hue_saturation_brightness_opacity(
        platform: Platform,
        hue: f64,
        saturation: f64,
        brightness: f64,
        opacity: f64,
    ) -> Color {
        let _ = (hue, saturation, brightness, opacity);
        platform.never()
    }

    /// `SwiftUI.Color.gradient`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gradient"))]
    pub fn gradient(&self) -> AnyGradient {
        match self.absent {}
    }

    /// `SwiftUI.Color.red`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "red"))]
    pub fn red(platform: Platform) -> Color {
        platform.never()
    }

    /// `SwiftUI.Color.orange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "orange"))]
    pub fn orange(platform: Platform) -> Color {
        platform.never()
    }

    /// `SwiftUI.Color.yellow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "yellow"))]
    pub fn yellow(platform: Platform) -> Color {
        platform.never()
    }

    /// `SwiftUI.Color.green`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "green"))]
    pub fn green(platform: Platform) -> Color {
        platform.never()
    }
}

impl Color {
    /// `SwiftUI.Color.mint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mint"))]
    pub fn mint(platform: Platform) -> Color {
        platform.never()
    }

    /// `SwiftUI.Color.teal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "teal"))]
    pub fn teal(platform: Platform) -> Color {
        platform.never()
    }

    /// `SwiftUI.Color.cyan`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cyan"))]
    pub fn cyan(platform: Platform) -> Color {
        platform.never()
    }

    /// `SwiftUI.Color.blue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "blue"))]
    pub fn blue(platform: Platform) -> Color {
        platform.never()
    }

    /// `SwiftUI.Color.indigo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "indigo"))]
    pub fn indigo(platform: Platform) -> Color {
        platform.never()
    }

    /// `SwiftUI.Color.purple`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "purple"))]
    pub fn purple(platform: Platform) -> Color {
        platform.never()
    }

    /// `SwiftUI.Color.pink`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pink"))]
    pub fn pink(platform: Platform) -> Color {
        platform.never()
    }

    /// `SwiftUI.Color.brown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "brown"))]
    pub fn brown(platform: Platform) -> Color {
        platform.never()
    }

    /// `SwiftUI.Color.white`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "white"))]
    pub fn white(platform: Platform) -> Color {
        platform.never()
    }

    /// `SwiftUI.Color.gray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gray"))]
    pub fn gray(platform: Platform) -> Color {
        platform.never()
    }
}
