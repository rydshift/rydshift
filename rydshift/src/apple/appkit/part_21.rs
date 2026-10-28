// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilityRole {
    /// `AppKit.NSAccessibility.Role.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsAccessibilityRole {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.unknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unknown"))]
    pub fn unknown(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.button`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "button"))]
    pub fn button(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.radioButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "radioButton"))]
    pub fn radio_button(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.checkBox`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "checkBox"))]
    pub fn check_box(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.slider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "slider"))]
    pub fn slider(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.tabGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tabGroup"))]
    pub fn tab_group(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.textField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "textField"))]
    pub fn text_field(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.staticText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "staticText"))]
    pub fn static_text(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.textArea`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "textArea"))]
    pub fn text_area(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }
}

impl NsAccessibilityRole {
    /// `AppKit.NSAccessibility.Role.scrollArea`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "scrollArea"))]
    pub fn scroll_area(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.popUpButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "popUpButton"))]
    pub fn pop_up_button(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.menuButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "menuButton"))]
    pub fn menu_button(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.table`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "table"))]
    pub fn table(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.application`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "application"))]
    pub fn application(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.group`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "group"))]
    pub fn group(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.radioGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "radioGroup"))]
    pub fn radio_group(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.list`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "list"))]
    pub fn list(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.scrollBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "scrollBar"))]
    pub fn scroll_bar(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.valueIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "valueIndicator"))]
    pub fn value_indicator(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }
}

impl NsAccessibilityRole {
    /// `AppKit.NSAccessibility.Role.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "image"))]
    pub fn image(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.menuBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "menuBar"))]
    pub fn menu_bar(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.menuBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "menuBarItem"))]
    pub fn menu_bar_item(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "menu"))]
    pub fn menu(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.menuItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "menuItem"))]
    pub fn menu_item(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.column`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "column"))]
    pub fn column(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.row`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "row"))]
    pub fn row(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.toolbar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "toolbar"))]
    pub fn toolbar(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.busyIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "busyIndicator"))]
    pub fn busy_indicator(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Role.progressIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "progressIndicator"))]
    pub fn progress_indicator(platform: Platform) -> NsAccessibilityRole {
        platform.never()
    }
}
