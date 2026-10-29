// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSliderAccessory {
    /// `AppKit.NSSliderAccessory.setAccessibilityMaxValue(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMaxValue(_:)")
    )]
    pub fn set_accessibility_max_value(&self, accessibility_max_value: Option<&NsObject>) {
        let _ = accessibility_max_value;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityLinkedUIElements(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityLinkedUIElements(_:)")
    )]
    pub fn set_accessibility_linked_ui_elements(
        &self,
        accessibility_linked_ui_elements: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_linked_ui_elements;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityWindow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityWindow(_:)"))]
    pub fn set_accessibility_window(&self, accessibility_window: Option<&NsObject>) {
        let _ = accessibility_window;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityIdentifier()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityIdentifier()"))]
    pub fn accessibility_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityIdentifier(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityIdentifier(_:)")
    )]
    pub fn set_accessibility_identifier(&self, accessibility_identifier: Option<&str>) {
        let _ = accessibility_identifier;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityHelp()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityHelp()"))]
    pub fn accessibility_help(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityHelp(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityHelp(_:)"))]
    pub fn set_accessibility_help(&self, accessibility_help: Option<&str>) {
        let _ = accessibility_help;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityFilename()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityFilename()"))]
    pub fn accessibility_filename(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityFilename(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityFilename(_:)")
    )]
    pub fn set_accessibility_filename(&self, accessibility_filename: Option<&str>) {
        let _ = accessibility_filename;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.isAccessibilityExpanded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityExpanded()"))]
    pub fn is_accessibility_expanded(&self) -> bool {
        match self.absent {}
    }
}

impl NsSliderAccessory {
    /// `AppKit.NSSliderAccessory.setAccessibilityExpanded(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityExpanded(_:)")
    )]
    pub fn set_accessibility_expanded(&self, accessibility_expanded: bool) {
        let _ = accessibility_expanded;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.isAccessibilityEdited()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityEdited()"))]
    pub fn is_accessibility_edited(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityEdited(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityEdited(_:)"))]
    pub fn set_accessibility_edited(&self, accessibility_edited: bool) {
        let _ = accessibility_edited;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.isAccessibilityEnabled()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityEnabled()"))]
    pub fn is_accessibility_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityEnabled(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityEnabled(_:)"))]
    pub fn set_accessibility_enabled(&self, accessibility_enabled: bool) {
        let _ = accessibility_enabled;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityChildren(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityChildren(_:)")
    )]
    pub fn set_accessibility_children(&self, accessibility_children: Option<&[&NsObject]>) {
        let _ = accessibility_children;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityChildrenInNavigationOrder()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityChildrenInNavigationOrder()")
    )]
    pub fn accessibility_children_in_navigation_order(
        &self,
    ) -> Option<Vec<AnyNsAccessibilityElementProtocol>> {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityChildrenInNavigationOrder(_:)`.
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

    /// `AppKit.NSSliderAccessory.setAccessibilityClearButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityClearButton(_:)")
    )]
    pub fn set_accessibility_clear_button(&self, accessibility_clear_button: Option<&NsObject>) {
        let _ = accessibility_clear_button;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityCancelButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCancelButton(_:)")
    )]
    pub fn set_accessibility_cancel_button(&self, accessibility_cancel_button: Option<&NsObject>) {
        let _ = accessibility_cancel_button;
        match self.absent {}
    }
}
