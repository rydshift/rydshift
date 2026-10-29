// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiColor {
    /// `UIKit.UIColor.secondaryLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "secondaryLabel"))]
    pub fn secondary_label(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.tertiaryLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tertiaryLabel"))]
    pub fn tertiary_label(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.quaternaryLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "quaternaryLabel"))]
    pub fn quaternary_label(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.link`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "link"))]
    pub fn link(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.placeholderText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "placeholderText"))]
    pub fn placeholder_text(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.separator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "separator"))]
    pub fn separator(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.opaqueSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "opaqueSeparator"))]
    pub fn opaque_separator(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemBackground"))]
    pub fn system_background(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.secondarySystemBackground`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "secondarySystemBackground")
    )]
    pub fn secondary_system_background(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.tertiarySystemBackground`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "tertiarySystemBackground")
    )]
    pub fn tertiary_system_background(platform: Platform) -> UiColor {
        platform.never()
    }
}

impl UiColor {
    /// `UIKit.UIColor.systemGroupedBackground`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "systemGroupedBackground")
    )]
    pub fn system_grouped_background(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.secondarySystemGroupedBackground`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "secondarySystemGroupedBackground")
    )]
    pub fn secondary_system_grouped_background(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.tertiarySystemGroupedBackground`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "tertiarySystemGroupedBackground")
    )]
    pub fn tertiary_system_grouped_background(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.systemFill`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemFill"))]
    pub fn system_fill(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.secondarySystemFill`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "secondarySystemFill")
    )]
    pub fn secondary_system_fill(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.tertiarySystemFill`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tertiarySystemFill"))]
    pub fn tertiary_system_fill(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.quaternarySystemFill`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "quaternarySystemFill")
    )]
    pub fn quaternary_system_fill(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.lightText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lightText"))]
    pub fn light_text(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.darkText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "darkText"))]
    pub fn dark_text(platform: Platform) -> UiColor {
        platform.never()
    }

    /// `UIKit.UIColor.init(white:alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(white:alpha:)"))]
    pub fn with_white_alpha(platform: Platform, white: f64, alpha: f64) -> UiColor {
        let _ = (white, alpha);
        platform.never()
    }
}
