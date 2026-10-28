// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollisionBehaviorMode {
    /// `UIKit.UICollisionBehavior.Mode.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "items", main_actor))]
    pub fn items(main: MainThread) -> UiCollisionBehaviorMode {
        main.never()
    }

    /// `UIKit.UICollisionBehavior.Mode.boundaries`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "boundaries", main_actor)
    )]
    pub fn boundaries(main: MainThread) -> UiCollisionBehaviorMode {
        main.never()
    }

    /// `UIKit.UICollisionBehavior.Mode.everything`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "everything", main_actor)
    )]
    pub fn everything(main: MainThread) -> UiCollisionBehaviorMode {
        main.never()
    }
}

/// `UIKit.UIColor`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIColor"))]
pub struct UiColor {
    pub(crate) absent: Absent,
}

impl Clone for UiColor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiColor {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiColor> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiColor) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiColor {
    /// `UIKit.UIColor.init(white:alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(white:alpha:)"))]
    pub fn with_white_alpha(platform: Platform, white: f64, alpha: f64) -> UiColor {
        let _ = (white, alpha);
        platform.never()
    }

    /// `UIKit.UIColor.init(hue:saturation:brightness:alpha:)`.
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
    ) -> UiColor {
        let _ = (hue, saturation, brightness, alpha);
        platform.never()
    }

    /// `UIKit.UIColor.init(red:green:blue:alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(red:green:blue:alpha:)"))]
    pub fn with_red_green_blue_alpha(
        platform: Platform,
        red: f64,
        green: f64,
        blue: f64,
        alpha: f64,
    ) -> UiColor {
        let _ = (red, green, blue, alpha);
        platform.never()
    }

    /// `UIKit.UIColor.init(displayP3Red:green:blue:alpha:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(displayP3Red:green:blue:alpha:)")
    )]
    pub fn with_display_p3_red_green_blue_alpha(
        platform: Platform,
        display_p_3_red: f64,
        green: f64,
        blue: f64,
        alpha: f64,
    ) -> UiColor {
        let _ = (display_p_3_red, green, blue, alpha);
        platform.never()
    }

    /// `UIKit.UIColor.init(cgColor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgColor:)"))]
    pub fn with_cg_color(platform: Platform, cg_color: &CgColor) -> UiColor {
        let _ = cg_color;
        platform.never()
    }

    /// `UIKit.UIColor.init(patternImage:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(patternImage:)"))]
    pub fn with_pattern_image(platform: Platform, image: &UiImage) -> UiColor {
        let _ = image;
        platform.never()
    }

    /// `UIKit.UIColor.init(red:green:blue:alpha:exposure:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(red:green:blue:alpha:exposure:)",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn with_red_green_blue_alpha_exposure(
        platform: Platform,
        since: SinceIos26_0Catalyst26_0,
        red: f64,
        green: f64,
        blue: f64,
        alpha: f64,
        exposure: f64,
    ) -> UiColor {
        let _ = (since, red, green, blue, alpha, exposure);
        platform.never()
    }

    /// `UIKit.UIColor.init(red:green:blue:alpha:linearExposure:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(red:green:blue:alpha:linearExposure:)",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn with_red_green_blue_alpha_linear_exposure(
        platform: Platform,
        since: SinceIos26_0Catalyst26_0,
        red: f64,
        green: f64,
        blue: f64,
        alpha: f64,
        linear_exposure: f64,
    ) -> UiColor {
        let _ = (since, red, green, blue, alpha, linear_exposure);
        platform.never()
    }

    /// `UIKit.UIColor.applyingContentHeadroom(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "applyingContentHeadroom(_:)",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn applying_content_headroom(
        &self,
        since: SinceIos26_0Catalyst26_0,
        content_headroom: f64,
    ) -> UiColor {
        let _ = (since, content_headroom);
        match self.absent {}
    }

    /// `UIKit.UIColor.black`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "black"))]
    pub fn black(platform: Platform) -> UiColor {
        platform.never()
    }
}
