// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilityElement {
    /// `AppKit.NSAccessibilityElement.isAccessibilityAlternateUIVisible()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isAccessibilityAlternateUIVisible()")
    )]
    pub fn is_accessibility_alternate_ui_visible(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityAlternateUIVisible(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityAlternateUIVisible(_:)")
    )]
    pub fn set_accessibility_alternate_ui_visible(&self, accessibility_alternate_ui_visible: bool) {
        let _ = accessibility_alternate_ui_visible;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilitySharedFocusElements(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySharedFocusElements(_:)")
    )]
    pub fn set_accessibility_shared_focus_elements(
        &self,
        accessibility_shared_focus_elements: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_shared_focus_elements;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.isAccessibilityRequired()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityRequired()"))]
    pub fn is_accessibility_required(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityRequired(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityRequired(_:)")
    )]
    pub fn set_accessibility_required(&self, accessibility_required: bool) {
        let _ = accessibility_required;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.accessibilityCustomRotors()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityCustomRotors()"))]
    pub fn accessibility_custom_rotors(&self) -> Vec<NsAccessibilityCustomRotor> {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityCustomRotors(_:)`.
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

    /// `AppKit.NSAccessibilityElement.accessibilityUserInputLabels()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityUserInputLabels()")
    )]
    pub fn accessibility_user_input_labels(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityUserInputLabels(_:)`.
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

    /// `AppKit.NSAccessibilityElement.accessibilityAttributedUserInputLabels()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityAttributedUserInputLabels()")
    )]
    pub fn accessibility_attributed_user_input_labels(&self) -> Option<Vec<NsAttributedString>> {
        match self.absent {}
    }
}

impl NsAccessibilityElement {
    /// `AppKit.NSAccessibilityElement.setAccessibilityAttributedUserInputLabels(_:)`.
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

    /// `AppKit.NSAccessibilityElement.setAccessibilityApplicationFocusedUIElement(_:)`.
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

    /// `AppKit.NSAccessibilityElement.setAccessibilityMainWindow(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMainWindow(_:)")
    )]
    pub fn set_accessibility_main_window(&self, accessibility_main_window: Option<&NsObject>) {
        let _ = accessibility_main_window;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.isAccessibilityHidden()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityHidden()"))]
    pub fn is_accessibility_hidden(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityHidden(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityHidden(_:)"))]
    pub fn set_accessibility_hidden(&self, accessibility_hidden: bool) {
        let _ = accessibility_hidden;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.isAccessibilityFrontmost()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityFrontmost()"))]
    pub fn is_accessibility_frontmost(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityFrontmost(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityFrontmost(_:)")
    )]
    pub fn set_accessibility_frontmost(&self, accessibility_frontmost: bool) {
        let _ = accessibility_frontmost;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityFocusedWindow(_:)`.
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

    /// `AppKit.NSAccessibilityElement.setAccessibilityWindows(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityWindows(_:)"))]
    pub fn set_accessibility_windows(&self, accessibility_windows: Option<&[&NsObject]>) {
        let _ = accessibility_windows;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityExtrasMenuBar(_:)`.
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
}
