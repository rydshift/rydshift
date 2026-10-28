// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilitySortDirectionValue {
    /// `AppKit.NSAccessibility.SortDirectionValue.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAccessibilitySortDirectionValue {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibility.SortDirectionValue.ascending`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ascending"))]
    pub fn ascending(platform: Platform) -> NsAccessibilitySortDirectionValue {
        platform.never()
    }

    /// `AppKit.NSAccessibility.SortDirectionValue.descending`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "descending"))]
    pub fn descending(platform: Platform) -> NsAccessibilitySortDirectionValue {
        platform.never()
    }

    /// `AppKit.NSAccessibility.SortDirectionValue.unknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unknown"))]
    pub fn unknown(platform: Platform) -> NsAccessibilitySortDirectionValue {
        platform.never()
    }
}

/// `any AppKit.NSAccessibilityStaticText`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSAccessibilityStaticText")
)]
pub struct AnyNsAccessibilityStaticText {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAccessibilityStaticText {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAccessibilityStaticText {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAccessibilityStaticText) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any AppKit.NSAccessibilityStepper`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSAccessibilityStepper")
)]
pub struct AnyNsAccessibilityStepper {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAccessibilityStepper {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAccessibilityStepper {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAccessibilityStepper) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSAccessibility.Subrole`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSAccessibility.Subrole")
)]
pub struct NsAccessibilitySubrole {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilitySubrole {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAccessibilitySubrole {
    /// `AppKit.NSAccessibility.Subrole.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsAccessibilitySubrole {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.unknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unknown"))]
    pub fn unknown(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.closeButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "closeButton"))]
    pub fn close_button(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.zoomButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zoomButton"))]
    pub fn zoom_button(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.minimizeButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "minimizeButton"))]
    pub fn minimize_button(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.toolbarButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "toolbarButton"))]
    pub fn toolbar_button(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.tableRow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tableRow"))]
    pub fn table_row(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.outlineRow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "outlineRow"))]
    pub fn outline_row(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.secureTextField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "secureTextField"))]
    pub fn secure_text_field(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.standardWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standardWindow"))]
    pub fn standard_window(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }
}

impl NsAccessibilitySubrole {
    /// `AppKit.NSAccessibility.Subrole.dialog`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "dialog"))]
    pub fn dialog(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.systemDialog`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemDialog"))]
    pub fn system_dialog(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.floatingWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "floatingWindow"))]
    pub fn floating_window(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.systemFloatingWindow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "systemFloatingWindow")
    )]
    pub fn system_floating_window(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.incrementArrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "incrementArrow"))]
    pub fn increment_arrow(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.decrementArrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "decrementArrow"))]
    pub fn decrement_arrow(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.incrementPage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "incrementPage"))]
    pub fn increment_page(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.decrementPage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "decrementPage"))]
    pub fn decrement_page(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.searchField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "searchField"))]
    pub fn search_field(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Subrole.textAttachment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "textAttachment"))]
    pub fn text_attachment(platform: Platform) -> NsAccessibilitySubrole {
        platform.never()
    }
}
