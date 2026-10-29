// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplication {
    /// `AppKit.NSApplication.accessibilityHorizontalUnits()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityHorizontalUnits()")
    )]
    pub fn accessibility_horizontal_units(&self) -> NsAccessibilityUnits {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityHorizontalUnits(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityHorizontalUnits(_:)")
    )]
    pub fn set_accessibility_horizontal_units(
        &self,
        accessibility_horizontal_units: NsAccessibilityUnits,
    ) {
        let _ = accessibility_horizontal_units;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityVerticalUnits()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityVerticalUnits()")
    )]
    pub fn accessibility_vertical_units(&self) -> NsAccessibilityUnits {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityVerticalUnits(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityVerticalUnits(_:)")
    )]
    pub fn set_accessibility_vertical_units(
        &self,
        accessibility_vertical_units: NsAccessibilityUnits,
    ) {
        let _ = accessibility_vertical_units;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityHorizontalUnitDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityHorizontalUnitDescription()")
    )]
    pub fn accessibility_horizontal_unit_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityHorizontalUnitDescription(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityHorizontalUnitDescription(_:)")
    )]
    pub fn set_accessibility_horizontal_unit_description(
        &self,
        accessibility_horizontal_unit_description: Option<&str>,
    ) {
        let _ = accessibility_horizontal_unit_description;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityVerticalUnitDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityVerticalUnitDescription()")
    )]
    pub fn accessibility_vertical_unit_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityVerticalUnitDescription(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityVerticalUnitDescription(_:)")
    )]
    pub fn set_accessibility_vertical_unit_description(
        &self,
        accessibility_vertical_unit_description: Option<&str>,
    ) {
        let _ = accessibility_vertical_unit_description;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityHandles(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityHandles(_:)"))]
    pub fn set_accessibility_handles(&self, accessibility_handles: Option<&[&NsObject]>) {
        let _ = accessibility_handles;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityWarningValue(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityWarningValue(_:)")
    )]
    pub fn set_accessibility_warning_value(&self, accessibility_warning_value: Option<&NsObject>) {
        let _ = accessibility_warning_value;
        match self.absent {}
    }
}

impl NsApplication {
    /// `AppKit.NSApplication.setAccessibilityCriticalValue(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCriticalValue(_:)")
    )]
    pub fn set_accessibility_critical_value(
        &self,
        accessibility_critical_value: Option<&NsObject>,
    ) {
        let _ = accessibility_critical_value;
        match self.absent {}
    }

    /// `AppKit.NSApplication.isAccessibilityDisclosed()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityDisclosed()"))]
    pub fn is_accessibility_disclosed(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityDisclosed(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDisclosed(_:)")
    )]
    pub fn set_accessibility_disclosed(&self, accessibility_disclosed: bool) {
        let _ = accessibility_disclosed;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityDisclosedByRow(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDisclosedByRow(_:)")
    )]
    pub fn set_accessibility_disclosed_by_row(
        &self,
        accessibility_disclosed_by_row: Option<&NsObject>,
    ) {
        let _ = accessibility_disclosed_by_row;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityDisclosedRows(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDisclosedRows(_:)")
    )]
    pub fn set_accessibility_disclosed_rows(
        &self,
        accessibility_disclosed_rows: Option<&NsObject>,
    ) {
        let _ = accessibility_disclosed_rows;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityDisclosureLevel()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDisclosureLevel()")
    )]
    pub fn accessibility_disclosure_level(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityDisclosureLevel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDisclosureLevel(_:)")
    )]
    pub fn set_accessibility_disclosure_level(&self, accessibility_disclosure_level: isize) {
        let _ = accessibility_disclosure_level;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityMarkerUIElements(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMarkerUIElements(_:)")
    )]
    pub fn set_accessibility_marker_ui_elements(
        &self,
        accessibility_marker_ui_elements: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_marker_ui_elements;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityMarkerValues(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMarkerValues(_:)")
    )]
    pub fn set_accessibility_marker_values(&self, accessibility_marker_values: Option<&NsObject>) {
        let _ = accessibility_marker_values;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityMarkerGroupUIElement(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMarkerGroupUIElement(_:)")
    )]
    pub fn set_accessibility_marker_group_ui_element(
        &self,
        accessibility_marker_group_ui_element: Option<&NsObject>,
    ) {
        let _ = accessibility_marker_group_ui_element;
        match self.absent {}
    }
}
