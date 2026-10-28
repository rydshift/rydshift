// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSliderAccessory {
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

    /// `AppKit.NSSliderAccessory.accessibilityLabelValue()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabelValue()"))]
    pub fn accessibility_label_value(&self) -> f32 {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityLabelValue(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityLabelValue(_:)")
    )]
    pub fn set_accessibility_label_value(&self, accessibility_label_value: f32) {
        let _ = accessibility_label_value;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilitySplitters(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySplitters(_:)")
    )]
    pub fn set_accessibility_splitters(&self, accessibility_splitters: Option<&[&NsObject]>) {
        let _ = accessibility_splitters;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityDecrementButton(_:)`.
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

    /// `AppKit.NSSliderAccessory.setAccessibilityIncrementButton(_:)`.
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

    /// `AppKit.NSSliderAccessory.setAccessibilityTabs(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityTabs(_:)"))]
    pub fn set_accessibility_tabs(&self, accessibility_tabs: Option<&[&NsObject]>) {
        let _ = accessibility_tabs;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityHeader(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityHeader(_:)"))]
    pub fn set_accessibility_header(&self, accessibility_header: Option<&NsObject>) {
        let _ = accessibility_header;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityColumnCount()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityColumnCount()"))]
    pub fn accessibility_column_count(&self) -> isize {
        match self.absent {}
    }
}

impl NsSliderAccessory {
    /// `AppKit.NSSliderAccessory.setAccessibilityColumnCount(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityColumnCount(_:)")
    )]
    pub fn set_accessibility_column_count(&self, accessibility_column_count: isize) {
        let _ = accessibility_column_count;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityRowCount()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRowCount()"))]
    pub fn accessibility_row_count(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityRowCount(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityRowCount(_:)")
    )]
    pub fn set_accessibility_row_count(&self, accessibility_row_count: isize) {
        let _ = accessibility_row_count;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityIndex()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityIndex()"))]
    pub fn accessibility_index(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityIndex(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityIndex(_:)"))]
    pub fn set_accessibility_index(&self, accessibility_index: isize) {
        let _ = accessibility_index;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityColumns(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityColumns(_:)"))]
    pub fn set_accessibility_columns(&self, accessibility_columns: Option<&[&NsObject]>) {
        let _ = accessibility_columns;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityRows(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityRows(_:)"))]
    pub fn set_accessibility_rows(&self, accessibility_rows: Option<&[&NsObject]>) {
        let _ = accessibility_rows;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityVisibleRows(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityVisibleRows(_:)")
    )]
    pub fn set_accessibility_visible_rows(&self, accessibility_visible_rows: Option<&[&NsObject]>) {
        let _ = accessibility_visible_rows;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilitySelectedRows(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySelectedRows(_:)")
    )]
    pub fn set_accessibility_selected_rows(
        &self,
        accessibility_selected_rows: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_selected_rows;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityVisibleColumns(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityVisibleColumns(_:)")
    )]
    pub fn set_accessibility_visible_columns(
        &self,
        accessibility_visible_columns: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_visible_columns;
        match self.absent {}
    }
}
