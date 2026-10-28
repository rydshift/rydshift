// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSAccessibilityRadioButton`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSAccessibilityRadioButton")
)]
pub struct AnyNsAccessibilityRadioButton {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAccessibilityRadioButton {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAccessibilityRadioButton {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAccessibilityRadioButton) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSAccessibility.Role`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSAccessibility.Role")
)]
pub struct NsAccessibilityRole {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilityRole {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
