// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSliderAccessory {
    /// `AppKit.NSSliderAccessory.isAccessibilityProtectedContent()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isAccessibilityProtectedContent()")
    )]
    pub fn is_accessibility_protected_content(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityProtectedContent(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityProtectedContent(_:)")
    )]
    pub fn set_accessibility_protected_content(&self, accessibility_protected_content: bool) {
        let _ = accessibility_protected_content;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityContents(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityContents(_:)")
    )]
    pub fn set_accessibility_contents(&self, accessibility_contents: Option<&[&NsObject]>) {
        let _ = accessibility_contents;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityLabel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabel()"))]
    pub fn accessibility_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityLabel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityLabel(_:)"))]
    pub fn set_accessibility_label(&self, accessibility_label: Option<&str>) {
        let _ = accessibility_label;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.isAccessibilityAlternateUIVisible()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isAccessibilityAlternateUIVisible()")
    )]
    pub fn is_accessibility_alternate_ui_visible(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityAlternateUIVisible(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityAlternateUIVisible(_:)")
    )]
    pub fn set_accessibility_alternate_ui_visible(&self, accessibility_alternate_ui_visible: bool) {
        let _ = accessibility_alternate_ui_visible;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilitySharedFocusElements(_:)`.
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

    /// `AppKit.NSSliderAccessory.isAccessibilityRequired()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityRequired()"))]
    pub fn is_accessibility_required(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityRequired(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityRequired(_:)")
    )]
    pub fn set_accessibility_required(&self, accessibility_required: bool) {
        let _ = accessibility_required;
        match self.absent {}
    }
}

impl NsSliderAccessory {
    /// `AppKit.NSSliderAccessory.accessibilityCustomRotors()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityCustomRotors()"))]
    pub fn accessibility_custom_rotors(&self) -> Vec<NsAccessibilityCustomRotor> {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityCustomRotors(_:)`.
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

    /// `AppKit.NSSliderAccessory.accessibilityUserInputLabels()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityUserInputLabels()")
    )]
    pub fn accessibility_user_input_labels(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityUserInputLabels(_:)`.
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

    /// `AppKit.NSSliderAccessory.accessibilityAttributedUserInputLabels()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityAttributedUserInputLabels()")
    )]
    pub fn accessibility_attributed_user_input_labels(&self) -> Option<Vec<NsAttributedString>> {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityAttributedUserInputLabels(_:)`.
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

    /// `AppKit.NSSliderAccessory.setAccessibilityApplicationFocusedUIElement(_:)`.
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

    /// `AppKit.NSSliderAccessory.setAccessibilityMainWindow(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMainWindow(_:)")
    )]
    pub fn set_accessibility_main_window(&self, accessibility_main_window: Option<&NsObject>) {
        let _ = accessibility_main_window;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.isAccessibilityHidden()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityHidden()"))]
    pub fn is_accessibility_hidden(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityHidden(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityHidden(_:)"))]
    pub fn set_accessibility_hidden(&self, accessibility_hidden: bool) {
        let _ = accessibility_hidden;
        match self.absent {}
    }
}
