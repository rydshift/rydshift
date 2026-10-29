// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsColor {
    /// `AppKit.NSColor.secondaryLabelColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "secondaryLabelColor")
    )]
    pub fn secondary_label_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.tertiaryLabelColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tertiaryLabelColor"))]
    pub fn tertiary_label_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.quaternaryLabelColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "quaternaryLabelColor")
    )]
    pub fn quaternary_label_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.quinaryLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "quinaryLabel"))]
    pub fn quinary_label(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.linkColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "linkColor"))]
    pub fn link_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.placeholderTextColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "placeholderTextColor")
    )]
    pub fn placeholder_text_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.windowFrameTextColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "windowFrameTextColor")
    )]
    pub fn window_frame_text_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.selectedMenuItemTextColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectedMenuItemTextColor")
    )]
    pub fn selected_menu_item_text_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.alternateSelectedControlTextColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alternateSelectedControlTextColor")
    )]
    pub fn alternate_selected_control_text_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.headerTextColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "headerTextColor"))]
    pub fn header_text_color(platform: Platform) -> NsColor {
        platform.never()
    }
}

impl NsColor {
    /// `AppKit.NSColor.separatorColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "separatorColor"))]
    pub fn separator_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.gridColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gridColor"))]
    pub fn grid_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.windowBackgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "windowBackgroundColor")
    )]
    pub fn window_background_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.underPageBackgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "underPageBackgroundColor")
    )]
    pub fn under_page_background_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.controlBackgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "controlBackgroundColor")
    )]
    pub fn control_background_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.selectedContentBackgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectedContentBackgroundColor")
    )]
    pub fn selected_content_background_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.unemphasizedSelectedContentBackgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "unemphasizedSelectedContentBackgroundColor")
    )]
    pub fn unemphasized_selected_content_background_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.alternatingContentBackgroundColors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alternatingContentBackgroundColors")
    )]
    pub fn alternating_content_background_colors(platform: Platform) -> Vec<NsColor> {
        platform.never()
    }

    /// `AppKit.NSColor.findHighlightColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "findHighlightColor"))]
    pub fn find_highlight_color(platform: Platform) -> NsColor {
        platform.never()
    }

    /// `AppKit.NSColor.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "textColor"))]
    pub fn text_color(platform: Platform) -> NsColor {
        platform.never()
    }
}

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
