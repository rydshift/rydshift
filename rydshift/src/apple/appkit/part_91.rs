// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCell {
    /// `AppKit.NSCell.isAccessibilityOrderedByRow()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isAccessibilityOrderedByRow()")
    )]
    pub fn is_accessibility_ordered_by_row(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityOrderedByRow(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityOrderedByRow(_:)")
    )]
    pub fn set_accessibility_ordered_by_row(&self, accessibility_ordered_by_row: bool) {
        let _ = accessibility_ordered_by_row;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityHorizontalUnits()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityHorizontalUnits()")
    )]
    pub fn accessibility_horizontal_units(&self) -> NsAccessibilityUnits {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityHorizontalUnits(_:)`.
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

    /// `AppKit.NSCell.accessibilityVerticalUnits()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityVerticalUnits()")
    )]
    pub fn accessibility_vertical_units(&self) -> NsAccessibilityUnits {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityVerticalUnits(_:)`.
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

    /// `AppKit.NSCell.accessibilityHorizontalUnitDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityHorizontalUnitDescription()")
    )]
    pub fn accessibility_horizontal_unit_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityHorizontalUnitDescription(_:)`.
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

    /// `AppKit.NSCell.accessibilityVerticalUnitDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityVerticalUnitDescription()")
    )]
    pub fn accessibility_vertical_unit_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityVerticalUnitDescription(_:)`.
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
}

impl NsCell {
    /// `AppKit.NSCell.setAccessibilityHandles(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityHandles(_:)"))]
    pub fn set_accessibility_handles(&self, accessibility_handles: Option<&[&NsObject]>) {
        let _ = accessibility_handles;
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityWarningValue(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityWarningValue(_:)")
    )]
    pub fn set_accessibility_warning_value(&self, accessibility_warning_value: Option<&NsObject>) {
        let _ = accessibility_warning_value;
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityCriticalValue(_:)`.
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

    /// `AppKit.NSCell.isAccessibilityDisclosed()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityDisclosed()"))]
    pub fn is_accessibility_disclosed(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityDisclosed(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDisclosed(_:)")
    )]
    pub fn set_accessibility_disclosed(&self, accessibility_disclosed: bool) {
        let _ = accessibility_disclosed;
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityDisclosedByRow(_:)`.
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

    /// `AppKit.NSCell.setAccessibilityDisclosedRows(_:)`.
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

    /// `AppKit.NSCell.accessibilityDisclosureLevel()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDisclosureLevel()")
    )]
    pub fn accessibility_disclosure_level(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityDisclosureLevel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDisclosureLevel(_:)")
    )]
    pub fn set_accessibility_disclosure_level(&self, accessibility_disclosure_level: isize) {
        let _ = accessibility_disclosure_level;
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityMarkerUIElements(_:)`.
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
}
