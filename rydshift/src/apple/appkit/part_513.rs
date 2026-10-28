// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
    /// `AppKit.NSView.accessibilityRoleDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRoleDescription()")
    )]
    pub fn accessibility_role_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityRoleDescription(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityRoleDescription(_:)")
    )]
    pub fn set_accessibility_role_description(&self, accessibility_role_description: Option<&str>) {
        let _ = accessibility_role_description;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilitySearchButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySearchButton(_:)")
    )]
    pub fn set_accessibility_search_button(&self, accessibility_search_button: Option<&NsObject>) {
        let _ = accessibility_search_button;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilitySearchMenu(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySearchMenu(_:)")
    )]
    pub fn set_accessibility_search_menu(&self, accessibility_search_menu: Option<&NsObject>) {
        let _ = accessibility_search_menu;
        match self.absent {}
    }

    /// `AppKit.NSView.isAccessibilitySelected()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilitySelected()"))]
    pub fn is_accessibility_selected(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilitySelected(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySelected(_:)")
    )]
    pub fn set_accessibility_selected(&self, accessibility_selected: bool) {
        let _ = accessibility_selected;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilitySelectedChildren(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySelectedChildren(_:)")
    )]
    pub fn set_accessibility_selected_children(
        &self,
        accessibility_selected_children: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_selected_children;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityServesAsTitleForUIElements(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityServesAsTitleForUIElements(_:)")
    )]
    pub fn set_accessibility_serves_as_title_for_ui_elements(
        &self,
        accessibility_serves_as_title_for_ui_elements: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_serves_as_title_for_ui_elements;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityShownMenu(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityShownMenu(_:)")
    )]
    pub fn set_accessibility_shown_menu(&self, accessibility_shown_menu: Option<&NsObject>) {
        let _ = accessibility_shown_menu;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityMinValue(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMinValue(_:)")
    )]
    pub fn set_accessibility_min_value(&self, accessibility_min_value: Option<&NsObject>) {
        let _ = accessibility_min_value;
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.setAccessibilityMaxValue(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMaxValue(_:)")
    )]
    pub fn set_accessibility_max_value(&self, accessibility_max_value: Option<&NsObject>) {
        let _ = accessibility_max_value;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityLinkedUIElements(_:)`.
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

    /// `AppKit.NSView.setAccessibilityWindow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityWindow(_:)"))]
    pub fn set_accessibility_window(&self, accessibility_window: Option<&NsObject>) {
        let _ = accessibility_window;
        match self.absent {}
    }

    /// `AppKit.NSView.accessibilityIdentifier()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityIdentifier()"))]
    pub fn accessibility_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityIdentifier(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityIdentifier(_:)")
    )]
    pub fn set_accessibility_identifier(&self, accessibility_identifier: Option<&str>) {
        let _ = accessibility_identifier;
        match self.absent {}
    }

    /// `AppKit.NSView.accessibilityHelp()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityHelp()"))]
    pub fn accessibility_help(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityHelp(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityHelp(_:)"))]
    pub fn set_accessibility_help(&self, accessibility_help: Option<&str>) {
        let _ = accessibility_help;
        match self.absent {}
    }

    /// `AppKit.NSView.accessibilityFilename()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityFilename()"))]
    pub fn accessibility_filename(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityFilename(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityFilename(_:)")
    )]
    pub fn set_accessibility_filename(&self, accessibility_filename: Option<&str>) {
        let _ = accessibility_filename;
        match self.absent {}
    }

    /// `AppKit.NSView.isAccessibilityExpanded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityExpanded()"))]
    pub fn is_accessibility_expanded(&self) -> bool {
        match self.absent {}
    }
}
