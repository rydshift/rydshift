// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplication {
    /// `AppKit.NSApplication.accessibilityUnits()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityUnits()"))]
    pub fn accessibility_units(&self) -> NsAccessibilityUnits {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityUnits(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityUnits(_:)"))]
    pub fn set_accessibility_units(&self, accessibility_units: NsAccessibilityUnits) {
        let _ = accessibility_units;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityUnitDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityUnitDescription()")
    )]
    pub fn accessibility_unit_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityUnitDescription(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityUnitDescription(_:)")
    )]
    pub fn set_accessibility_unit_description(&self, accessibility_unit_description: Option<&str>) {
        let _ = accessibility_unit_description;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityRulerMarkerType()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRulerMarkerType()")
    )]
    pub fn accessibility_ruler_marker_type(&self) -> NsAccessibilityRulerMarkerType {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityRulerMarkerType(_:)`.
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

    /// `AppKit.NSApplication.accessibilityMarkerTypeDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityMarkerTypeDescription()")
    )]
    pub fn accessibility_marker_type_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityMarkerTypeDescription(_:)`.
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

    /// `AppKit.NSApplication.setAccessibilityHorizontalScrollBar(_:)`.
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

    /// `AppKit.NSApplication.setAccessibilityVerticalScrollBar(_:)`.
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
}

impl NsApplication {
    /// `AppKit.NSApplication.accessibilityAllowedValues()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityAllowedValues()")
    )]
    pub fn accessibility_allowed_values(&self) -> Option<Vec<NsNumber>> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityAllowedValues(_:)`.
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

    /// `AppKit.NSApplication.setAccessibilityLabelUIElements(_:)`.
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

    /// `AppKit.NSApplication.accessibilityLabelValue()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabelValue()"))]
    pub fn accessibility_label_value(&self) -> f32 {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityLabelValue(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityLabelValue(_:)")
    )]
    pub fn set_accessibility_label_value(&self, accessibility_label_value: f32) {
        let _ = accessibility_label_value;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilitySplitters(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySplitters(_:)")
    )]
    pub fn set_accessibility_splitters(&self, accessibility_splitters: Option<&[&NsObject]>) {
        let _ = accessibility_splitters;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityDecrementButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDecrementButton(_:)")
    )]
    pub fn set_accessibility_decrement_button(
        &self,
        accessibility_decrement_button: Option<&NsObject>,
    ) {
        let _ = accessibility_decrement_button;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityIncrementButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityIncrementButton(_:)")
    )]
    pub fn set_accessibility_increment_button(
        &self,
        accessibility_increment_button: Option<&NsObject>,
    ) {
        let _ = accessibility_increment_button;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityTabs(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityTabs(_:)"))]
    pub fn set_accessibility_tabs(&self, accessibility_tabs: Option<&[&NsObject]>) {
        let _ = accessibility_tabs;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityHeader(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityHeader(_:)"))]
    pub fn set_accessibility_header(&self, accessibility_header: Option<&NsObject>) {
        let _ = accessibility_header;
        match self.absent {}
    }
}
