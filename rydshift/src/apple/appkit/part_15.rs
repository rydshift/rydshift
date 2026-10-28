// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilityElement {
    /// `AppKit.NSAccessibilityElement.accessibilityHorizontalUnitDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityHorizontalUnitDescription()")
    )]
    pub fn accessibility_horizontal_unit_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityHorizontalUnitDescription(_:)`.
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

    /// `AppKit.NSAccessibilityElement.accessibilityVerticalUnitDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityVerticalUnitDescription()")
    )]
    pub fn accessibility_vertical_unit_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityVerticalUnitDescription(_:)`.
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

    /// `AppKit.NSAccessibilityElement.setAccessibilityHandles(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityHandles(_:)"))]
    pub fn set_accessibility_handles(&self, accessibility_handles: Option<&[&NsObject]>) {
        let _ = accessibility_handles;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityWarningValue(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityWarningValue(_:)")
    )]
    pub fn set_accessibility_warning_value(&self, accessibility_warning_value: Option<&NsObject>) {
        let _ = accessibility_warning_value;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityCriticalValue(_:)`.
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

    /// `AppKit.NSAccessibilityElement.isAccessibilityDisclosed()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityDisclosed()"))]
    pub fn is_accessibility_disclosed(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityDisclosed(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDisclosed(_:)")
    )]
    pub fn set_accessibility_disclosed(&self, accessibility_disclosed: bool) {
        let _ = accessibility_disclosed;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityDisclosedByRow(_:)`.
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
}

impl NsAccessibilityElement {
    /// `AppKit.NSAccessibilityElement.setAccessibilityDisclosedRows(_:)`.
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

    /// `AppKit.NSAccessibilityElement.accessibilityDisclosureLevel()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDisclosureLevel()")
    )]
    pub fn accessibility_disclosure_level(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityDisclosureLevel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDisclosureLevel(_:)")
    )]
    pub fn set_accessibility_disclosure_level(&self, accessibility_disclosure_level: isize) {
        let _ = accessibility_disclosure_level;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityMarkerUIElements(_:)`.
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

    /// `AppKit.NSAccessibilityElement.setAccessibilityMarkerValues(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMarkerValues(_:)")
    )]
    pub fn set_accessibility_marker_values(&self, accessibility_marker_values: Option<&NsObject>) {
        let _ = accessibility_marker_values;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityMarkerGroupUIElement(_:)`.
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

    /// `AppKit.NSAccessibilityElement.accessibilityUnits()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityUnits()"))]
    pub fn accessibility_units(&self) -> NsAccessibilityUnits {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityUnits(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityUnits(_:)"))]
    pub fn set_accessibility_units(&self, accessibility_units: NsAccessibilityUnits) {
        let _ = accessibility_units;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.accessibilityUnitDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityUnitDescription()")
    )]
    pub fn accessibility_unit_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityUnitDescription(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityUnitDescription(_:)")
    )]
    pub fn set_accessibility_unit_description(&self, accessibility_unit_description: Option<&str>) {
        let _ = accessibility_unit_description;
        match self.absent {}
    }
}
