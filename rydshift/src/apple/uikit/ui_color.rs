// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    /// `UIKit.UIColor.systemRed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemRed"))]
    pub fn system_red(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemGreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemGreen"))]
    pub fn system_green(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemBlue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemBlue"))]
    pub fn system_blue(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemOrange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemOrange"))]
    pub fn system_orange(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemYellow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemYellow"))]
    pub fn system_yellow(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemPink`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemPink"))]
    pub fn system_pink(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemPurple`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemPurple"))]
    pub fn system_purple(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemTeal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemTeal"))]
    pub fn system_teal(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemIndigo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemIndigo"))]
    pub fn system_indigo(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemBrown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemBrown"))]
    pub fn system_brown(platform: Platform) -> UiColor {
        platform.never()
    }
}

impl UiColor {
    /// `UIKit.UIColor.systemMint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemMint"))]
    pub fn system_mint(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemCyan`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemCyan"))]
    pub fn system_cyan(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemGray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemGray"))]
    pub fn system_gray(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemGray2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemGray2"))]
    pub fn system_gray2(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemGray3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemGray3"))]
    pub fn system_gray3(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemGray4`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemGray4"))]
    pub fn system_gray4(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemGray5`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemGray5"))]
    pub fn system_gray5(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemGray6`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemGray6"))]
    pub fn system_gray6(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tintColor"))]
    pub fn tint_color(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "label"))]
    pub fn label(platform: Platform) -> UiColor {
        platform.never()
    }
}
