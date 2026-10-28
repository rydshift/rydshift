// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplication {
    /// `AppKit.NSApplication.setAccessibilityTitleUIElement(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityTitleUIElement(_:)")
    )]
    pub fn set_accessibility_title_ui_element(
        &self,
        accessibility_title_ui_element: Option<&NsObject>,
    ) {
        let _ = accessibility_title_ui_element;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityNextContents(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityNextContents(_:)")
    )]
    pub fn set_accessibility_next_contents(
        &self,
        accessibility_next_contents: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_next_contents;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityOrientation()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityOrientation()"))]
    pub fn accessibility_orientation(&self) -> NsAccessibilityOrientation {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityOrientation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityOrientation(_:)")
    )]
    pub fn set_accessibility_orientation(
        &self,
        accessibility_orientation: NsAccessibilityOrientation,
    ) {
        let _ = accessibility_orientation;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityOverflowButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityOverflowButton(_:)")
    )]
    pub fn set_accessibility_overflow_button(
        &self,
        accessibility_overflow_button: Option<&NsObject>,
    ) {
        let _ = accessibility_overflow_button;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityParent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityParent(_:)"))]
    pub fn set_accessibility_parent(&self, accessibility_parent: Option<&NsObject>) {
        let _ = accessibility_parent;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityPlaceholderValue()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPlaceholderValue()")
    )]
    pub fn accessibility_placeholder_value(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityPlaceholderValue(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityPlaceholderValue(_:)")
    )]
    pub fn set_accessibility_placeholder_value(
        &self,
        accessibility_placeholder_value: Option<&str>,
    ) {
        let _ = accessibility_placeholder_value;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityPreviousContents(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityPreviousContents(_:)")
    )]
    pub fn set_accessibility_previous_contents(
        &self,
        accessibility_previous_contents: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_previous_contents;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityRole()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRole()"))]
    pub fn accessibility_role(&self) -> Option<NsAccessibilityRole> {
        match self.absent {}
    }
}

impl NsApplication {
    /// `AppKit.NSApplication.setAccessibilityRole(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityRole(_:)"))]
    pub fn set_accessibility_role(&self, accessibility_role: Option<&NsAccessibilityRole>) {
        let _ = accessibility_role;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityRoleDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRoleDescription()")
    )]
    pub fn accessibility_role_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityRoleDescription(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityRoleDescription(_:)")
    )]
    pub fn set_accessibility_role_description(&self, accessibility_role_description: Option<&str>) {
        let _ = accessibility_role_description;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilitySearchButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySearchButton(_:)")
    )]
    pub fn set_accessibility_search_button(&self, accessibility_search_button: Option<&NsObject>) {
        let _ = accessibility_search_button;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilitySearchMenu(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySearchMenu(_:)")
    )]
    pub fn set_accessibility_search_menu(&self, accessibility_search_menu: Option<&NsObject>) {
        let _ = accessibility_search_menu;
        match self.absent {}
    }

    /// `AppKit.NSApplication.isAccessibilitySelected()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilitySelected()"))]
    pub fn is_accessibility_selected(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilitySelected(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySelected(_:)")
    )]
    pub fn set_accessibility_selected(&self, accessibility_selected: bool) {
        let _ = accessibility_selected;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilitySelectedChildren(_:)`.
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

    /// `AppKit.NSApplication.setAccessibilityServesAsTitleForUIElements(_:)`.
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

    /// `AppKit.NSApplication.setAccessibilityShownMenu(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityShownMenu(_:)")
    )]
    pub fn set_accessibility_shown_menu(&self, accessibility_shown_menu: Option<&NsObject>) {
        let _ = accessibility_shown_menu;
        match self.absent {}
    }
}
