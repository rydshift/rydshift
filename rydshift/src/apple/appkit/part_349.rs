// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSliderAccessory {
    /// `AppKit.NSSliderAccessory.setAccessibilityDisclosedByRow(_:)`.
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

    /// `AppKit.NSSliderAccessory.setAccessibilityDisclosedRows(_:)`.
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

    /// `AppKit.NSSliderAccessory.accessibilityDisclosureLevel()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDisclosureLevel()")
    )]
    pub fn accessibility_disclosure_level(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityDisclosureLevel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDisclosureLevel(_:)")
    )]
    pub fn set_accessibility_disclosure_level(&self, accessibility_disclosure_level: isize) {
        let _ = accessibility_disclosure_level;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityMarkerUIElements(_:)`.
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

    /// `AppKit.NSSliderAccessory.setAccessibilityMarkerValues(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMarkerValues(_:)")
    )]
    pub fn set_accessibility_marker_values(&self, accessibility_marker_values: Option<&NsObject>) {
        let _ = accessibility_marker_values;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityMarkerGroupUIElement(_:)`.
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

    /// `AppKit.NSSliderAccessory.accessibilityUnits()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityUnits()"))]
    pub fn accessibility_units(&self) -> NsAccessibilityUnits {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityUnits(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityUnits(_:)"))]
    pub fn set_accessibility_units(&self, accessibility_units: NsAccessibilityUnits) {
        let _ = accessibility_units;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityUnitDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityUnitDescription()")
    )]
    pub fn accessibility_unit_description(&self) -> Option<String> {
        match self.absent {}
    }
}

impl NsSliderAccessory {
    /// `AppKit.NSSliderAccessory.setAccessibilityUnitDescription(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityUnitDescription(_:)")
    )]
    pub fn set_accessibility_unit_description(&self, accessibility_unit_description: Option<&str>) {
        let _ = accessibility_unit_description;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityRulerMarkerType()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRulerMarkerType()")
    )]
    pub fn accessibility_ruler_marker_type(&self) -> NsAccessibilityRulerMarkerType {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityRulerMarkerType(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityRulerMarkerType(_:)")
    )]
    pub fn set_accessibility_ruler_marker_type(
        &self,
        accessibility_ruler_marker_type: NsAccessibilityRulerMarkerType,
    ) {
        let _ = accessibility_ruler_marker_type;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityMarkerTypeDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityMarkerTypeDescription()")
    )]
    pub fn accessibility_marker_type_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityMarkerTypeDescription(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMarkerTypeDescription(_:)")
    )]
    pub fn set_accessibility_marker_type_description(
        &self,
        accessibility_marker_type_description: Option<&str>,
    ) {
        let _ = accessibility_marker_type_description;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityHorizontalScrollBar(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityHorizontalScrollBar(_:)")
    )]
    pub fn set_accessibility_horizontal_scroll_bar(
        &self,
        accessibility_horizontal_scroll_bar: Option<&NsObject>,
    ) {
        let _ = accessibility_horizontal_scroll_bar;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityVerticalScrollBar(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityVerticalScrollBar(_:)")
    )]
    pub fn set_accessibility_vertical_scroll_bar(
        &self,
        accessibility_vertical_scroll_bar: Option<&NsObject>,
    ) {
        let _ = accessibility_vertical_scroll_bar;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityAllowedValues()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityAllowedValues()")
    )]
    pub fn accessibility_allowed_values(&self) -> Option<Vec<NsNumber>> {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityAllowedValues(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityAllowedValues(_:)")
    )]
    pub fn set_accessibility_allowed_values(
        &self,
        accessibility_allowed_values: Option<&[&NsNumber]>,
    ) {
        let _ = accessibility_allowed_values;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityLabelUIElements(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityLabelUIElements(_:)")
    )]
    pub fn set_accessibility_label_ui_elements(
        &self,
        accessibility_label_ui_elements: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_label_ui_elements;
        match self.absent {}
    }
}
