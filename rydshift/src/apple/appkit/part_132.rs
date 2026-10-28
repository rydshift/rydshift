// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsColor {
    /// `AppKit.NSColor.textBackgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textBackgroundColor")
    )]
    pub fn text_background_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.textInsertionPointColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textInsertionPointColor")
    )]
    pub fn text_insertion_point_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.selectedTextColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selectedTextColor"))]
    pub fn selected_text_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.selectedTextBackgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectedTextBackgroundColor")
    )]
    pub fn selected_text_background_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.unemphasizedSelectedTextBackgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "unemphasizedSelectedTextBackgroundColor")
    )]
    pub fn unemphasized_selected_text_background_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.unemphasizedSelectedTextColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "unemphasizedSelectedTextColor")
    )]
    pub fn unemphasized_selected_text_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.controlColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "controlColor"))]
    pub fn control_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.controlTextColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "controlTextColor"))]
    pub fn control_text_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.selectedControlColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectedControlColor")
    )]
    pub fn selected_control_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.selectedControlTextColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectedControlTextColor")
    )]
    pub fn selected_control_text_color(platform: Platform) -> NsColor {
        platform.never()
    }
}

impl NsColor {
    /// `AppKit.NSColor.disabledControlTextColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disabledControlTextColor")
    )]
    pub fn disabled_control_text_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.keyboardFocusIndicatorColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardFocusIndicatorColor")
    )]
    pub fn keyboard_focus_indicator_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.scrubberTexturedBackground`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "scrubberTexturedBackground")
    )]
    pub fn scrubber_textured_background(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.systemRed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemRed"))]
    pub fn system_red(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.systemGreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemGreen"))]
    pub fn system_green(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.systemBlue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemBlue"))]
    pub fn system_blue(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.systemOrange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemOrange"))]
    pub fn system_orange(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.systemYellow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemYellow"))]
    pub fn system_yellow(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.systemBrown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemBrown"))]
    pub fn system_brown(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.systemPink`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemPink"))]
    pub fn system_pink(platform: Platform) -> NsColor {
        platform.never()
    }
}

impl NsColor {
    /// `AppKit.NSColor.systemPurple`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemPurple"))]
    pub fn system_purple(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.systemGray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemGray"))]
    pub fn system_gray(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.systemTeal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemTeal"))]
    pub fn system_teal(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.systemIndigo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemIndigo"))]
    pub fn system_indigo(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.systemMint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemMint"))]
    pub fn system_mint(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.systemCyan`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemCyan"))]
    pub fn system_cyan(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.systemFill`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemFill"))]
    pub fn system_fill(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.secondarySystemFill`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "secondarySystemFill")
    )]
    pub fn secondary_system_fill(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.tertiarySystemFill`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tertiarySystemFill"))]
    pub fn tertiary_system_fill(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.quaternarySystemFill`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "quaternarySystemFill")
    )]
    pub fn quaternary_system_fill(platform: Platform) -> NsColor {
        platform.never()
    }
}
