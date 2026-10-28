// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilityRole {
    /// `AppKit.NSAccessibility.Role.window`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "window"))]
    pub fn window(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.drawer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "drawer"))]
    pub fn drawer(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.systemWide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemWide"))]
    pub fn system_wide(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.outline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "outline"))]
    pub fn outline(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.incrementor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "incrementor"))]
    pub fn incrementor(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.browser`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "browser"))]
    pub fn browser(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.comboBox`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "comboBox"))]
    pub fn combo_box(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.splitGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "splitGroup"))]
    pub fn split_group(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.splitter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "splitter"))]
    pub fn splitter(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.colorWell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "colorWell"))]
    pub fn color_well(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }
}

impl NsAccessibilityRole {
    /// `AppKit.NSAccessibility.Role.growArea`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "growArea"))]
    pub fn grow_area(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.sheet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sheet"))]
    pub fn sheet(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.helpTag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "helpTag"))]
    pub fn help_tag(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.matte`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "matte"))]
    pub fn matte(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.ruler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ruler"))]
    pub fn ruler(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.rulerMarker`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rulerMarker"))]
    pub fn ruler_marker(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.link`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "link"))]
    pub fn link(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.disclosureTriangle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "disclosureTriangle"))]
    pub fn disclosure_triangle(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.grid`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "grid"))]
    pub fn grid(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.relevanceIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "relevanceIndicator"))]
    pub fn relevance_indicator(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }
}

impl NsAccessibilityRole {
    /// `AppKit.NSAccessibility.Role.dateTimeAreaRole`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "dateTimeAreaRole"))]
    pub fn date_time_area_role(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.levelIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "levelIndicator"))]
    pub fn level_indicator(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.cell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cell"))]
    pub fn cell(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.popover`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "popover"))]
    pub fn popover(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.pageRole`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pageRole"))]
    pub fn page_role(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.headingRole`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "headingRole", available = "macOS 26.0")
    )]
    pub fn heading_role(platform: Platform, since: SinceMacos26_0) -> NsAccessibilityRole {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.listMarkerRole`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "listMarkerRole", available = "macOS 26.0")
    )]
    pub fn list_marker_role(platform: Platform, since: SinceMacos26_0) -> NsAccessibilityRole {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.webAreaRole`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "webAreaRole", available = "macOS 26.0")
    )]
    pub fn web_area_role(platform: Platform, since: SinceMacos26_0) -> NsAccessibilityRole {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.layoutArea`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "layoutArea"))]
    pub fn layout_area(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.layoutItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "layoutItem"))]
    pub fn layout_item(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }
}
