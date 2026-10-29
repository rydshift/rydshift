// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// `AppKit.NSWindow.setAccessibilityChildren(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityChildren(_:)")
    )]
    pub fn set_accessibility_children(&self, accessibility_children: Option<&[&NsObject]>) {
        let _ = accessibility_children;
        match self.absent {}
    }

    /// `AppKit.NSWindow.accessibilityChildrenInNavigationOrder()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityChildrenInNavigationOrder()")
    )]
    pub fn accessibility_children_in_navigation_order(
        &self,
    ) -> Option<Vec<AnyNsAccessibilityElementProtocol>> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAccessibilityChildrenInNavigationOrder(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityChildrenInNavigationOrder(_:)")
    )]
    pub fn set_accessibility_children_in_navigation_order(
        &self,
        accessibility_children_in_navigation_order: Option<&[&AnyNsAccessibilityElementProtocol]>,
    ) {
        let _ = accessibility_children_in_navigation_order;
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAccessibilityClearButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityClearButton(_:)")
    )]
    pub fn set_accessibility_clear_button(&self, accessibility_clear_button: Option<&NsObject>) {
        let _ = accessibility_clear_button;
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAccessibilityCancelButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCancelButton(_:)")
    )]
    pub fn set_accessibility_cancel_button(&self, accessibility_cancel_button: Option<&NsObject>) {
        let _ = accessibility_cancel_button;
        match self.absent {}
    }

    /// `AppKit.NSWindow.isAccessibilityProtectedContent()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isAccessibilityProtectedContent()")
    )]
    pub fn is_accessibility_protected_content(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAccessibilityProtectedContent(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityProtectedContent(_:)")
    )]
    pub fn set_accessibility_protected_content(&self, accessibility_protected_content: bool) {
        let _ = accessibility_protected_content;
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAccessibilityContents(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityContents(_:)")
    )]
    pub fn set_accessibility_contents(&self, accessibility_contents: Option<&[&NsObject]>) {
        let _ = accessibility_contents;
        match self.absent {}
    }

    /// `AppKit.NSWindow.accessibilityLabel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabel()"))]
    pub fn accessibility_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAccessibilityLabel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityLabel(_:)"))]
    pub fn set_accessibility_label(&self, accessibility_label: Option<&str>) {
        let _ = accessibility_label;
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.isAccessibilityAlternateUIVisible()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isAccessibilityAlternateUIVisible()")
    )]
    pub fn is_accessibility_alternate_ui_visible(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAccessibilityAlternateUIVisible(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityAlternateUIVisible(_:)")
    )]
    pub fn set_accessibility_alternate_ui_visible(&self, accessibility_alternate_ui_visible: bool) {
        let _ = accessibility_alternate_ui_visible;
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAccessibilitySharedFocusElements(_:)`.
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

    /// `AppKit.NSWindow.isAccessibilityRequired()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityRequired()"))]
    pub fn is_accessibility_required(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAccessibilityRequired(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityRequired(_:)")
    )]
    pub fn set_accessibility_required(&self, accessibility_required: bool) {
        let _ = accessibility_required;
        match self.absent {}
    }

    /// `AppKit.NSWindow.accessibilityCustomRotors()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityCustomRotors()"))]
    pub fn accessibility_custom_rotors(&self) -> Vec<NsAccessibilityCustomRotor> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAccessibilityCustomRotors(_:)`.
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

    /// `AppKit.NSWindow.accessibilityUserInputLabels()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityUserInputLabels()")
    )]
    pub fn accessibility_user_input_labels(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAccessibilityUserInputLabels(_:)`.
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

    /// `AppKit.NSWindow.accessibilityAttributedUserInputLabels()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityAttributedUserInputLabels()")
    )]
    pub fn accessibility_attributed_user_input_labels(&self) -> Option<Vec<NsAttributedString>> {
        match self.absent {}
    }
}
