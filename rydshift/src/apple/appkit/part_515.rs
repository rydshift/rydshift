// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
    /// `AppKit.NSView.accessibilityCustomRotors()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityCustomRotors()"))]
    pub fn accessibility_custom_rotors(&self) -> Vec<NsAccessibilityCustomRotor> {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityCustomRotors(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCustomRotors(_:)")
    )]
    pub fn set_accessibility_custom_rotors(
        &self,
        accessibility_custom_rotors: &[&NsAccessibilityCustomRotor],
    ) {
        let _ = accessibility_custom_rotors;
        match self.absent {}
    }

    /// `AppKit.NSView.accessibilityUserInputLabels()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityUserInputLabels()")
    )]
    pub fn accessibility_user_input_labels(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityUserInputLabels(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityUserInputLabels(_:)")
    )]
    pub fn set_accessibility_user_input_labels(
        &self,
        accessibility_user_input_labels: Option<&[&str]>,
    ) {
        let _ = accessibility_user_input_labels;
        match self.absent {}
    }

    /// `AppKit.NSView.accessibilityAttributedUserInputLabels()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityAttributedUserInputLabels()")
    )]
    pub fn accessibility_attributed_user_input_labels(&self) -> Option<Vec<NsAttributedString>> {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityAttributedUserInputLabels(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityAttributedUserInputLabels(_:)")
    )]
    pub fn set_accessibility_attributed_user_input_labels(
        &self,
        accessibility_attributed_user_input_labels: Option<&[&NsAttributedString]>,
    ) {
        let _ = accessibility_attributed_user_input_labels;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityApplicationFocusedUIElement(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityApplicationFocusedUIElement(_:)")
    )]
    pub fn set_accessibility_application_focused_ui_element(
        &self,
        accessibility_application_focused_ui_element: Option<&NsObject>,
    ) {
        let _ = accessibility_application_focused_ui_element;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityMainWindow(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMainWindow(_:)")
    )]
    pub fn set_accessibility_main_window(&self, accessibility_main_window: Option<&NsObject>) {
        let _ = accessibility_main_window;
        match self.absent {}
    }

    /// `AppKit.NSView.isAccessibilityHidden()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityHidden()"))]
    pub fn is_accessibility_hidden(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityHidden(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityHidden(_:)"))]
    pub fn set_accessibility_hidden(&self, accessibility_hidden: bool) {
        let _ = accessibility_hidden;
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.isAccessibilityFrontmost()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityFrontmost()"))]
    pub fn is_accessibility_frontmost(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityFrontmost(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityFrontmost(_:)")
    )]
    pub fn set_accessibility_frontmost(&self, accessibility_frontmost: bool) {
        let _ = accessibility_frontmost;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityFocusedWindow(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityFocusedWindow(_:)")
    )]
    pub fn set_accessibility_focused_window(
        &self,
        accessibility_focused_window: Option<&NsObject>,
    ) {
        let _ = accessibility_focused_window;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityWindows(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityWindows(_:)"))]
    pub fn set_accessibility_windows(&self, accessibility_windows: Option<&[&NsObject]>) {
        let _ = accessibility_windows;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityExtrasMenuBar(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityExtrasMenuBar(_:)")
    )]
    pub fn set_accessibility_extras_menu_bar(
        &self,
        accessibility_extras_menu_bar: Option<&NsObject>,
    ) {
        let _ = accessibility_extras_menu_bar;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityMenuBar(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityMenuBar(_:)"))]
    pub fn set_accessibility_menu_bar(&self, accessibility_menu_bar: Option<&NsObject>) {
        let _ = accessibility_menu_bar;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityColumnTitles(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityColumnTitles(_:)")
    )]
    pub fn set_accessibility_column_titles(
        &self,
        accessibility_column_titles: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_column_titles;
        match self.absent {}
    }

    /// `AppKit.NSView.isAccessibilityOrderedByRow()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isAccessibilityOrderedByRow()")
    )]
    pub fn is_accessibility_ordered_by_row(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityOrderedByRow(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityOrderedByRow(_:)")
    )]
    pub fn set_accessibility_ordered_by_row(&self, accessibility_ordered_by_row: bool) {
        let _ = accessibility_ordered_by_row;
        match self.absent {}
    }

    /// `AppKit.NSView.accessibilityHorizontalUnits()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityHorizontalUnits()")
    )]
    pub fn accessibility_horizontal_units(&self) -> NsAccessibilityUnits {
        match self.absent {}
    }
}
