// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMenu {
    /// `AppKit.NSMenu.setAccessibilityTopLevelUIElement(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityTopLevelUIElement(_:)")
    )]
    pub fn set_accessibility_top_level_ui_element(
        &self,
        accessibility_top_level_ui_element: Option<&NsObject>,
    ) {
        let _ = accessibility_top_level_ui_element;
        match self.absent {}
    }

    /// `AppKit.NSMenu.accessibilityURL()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityURL()"))]
    pub fn accessibility_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityURL(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityURL(_:)"))]
    pub fn set_accessibility_url(&self, accessibility_url: Option<&Url>) {
        let _ = accessibility_url;
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityValue(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityValue(_:)"))]
    pub fn set_accessibility_value(&self, accessibility_value: Option<&NsObject>) {
        let _ = accessibility_value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.accessibilityValueDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityValueDescription()")
    )]
    pub fn accessibility_value_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityValueDescription(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityValueDescription(_:)")
    )]
    pub fn set_accessibility_value_description(
        &self,
        accessibility_value_description: Option<&str>,
    ) {
        let _ = accessibility_value_description;
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityVisibleChildren(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityVisibleChildren(_:)")
    )]
    pub fn set_accessibility_visible_children(
        &self,
        accessibility_visible_children: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_visible_children;
        match self.absent {}
    }

    /// `AppKit.NSMenu.accessibilitySubrole()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilitySubrole()"))]
    pub fn accessibility_subrole(&self) -> Option<NsAccessibilitySubrole> {
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilitySubrole(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilitySubrole(_:)"))]
    pub fn set_accessibility_subrole(
        &self,
        accessibility_subrole: Option<&NsAccessibilitySubrole>,
    ) {
        let _ = accessibility_subrole;
        match self.absent {}
    }

    /// `AppKit.NSMenu.accessibilityTitle()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityTitle()"))]
    pub fn accessibility_title(&self) -> Option<String> {
        match self.absent {}
    }
}

impl NsMenu {
    /// `AppKit.NSMenu.setAccessibilityTitle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityTitle(_:)"))]
    pub fn set_accessibility_title(&self, accessibility_title: Option<&str>) {
        let _ = accessibility_title;
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityTitleUIElement(_:)`.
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

    /// `AppKit.NSMenu.setAccessibilityNextContents(_:)`.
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

    /// `AppKit.NSMenu.accessibilityOrientation()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityOrientation()"))]
    pub fn accessibility_orientation(&self) -> NsAccessibilityOrientation {
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityOrientation(_:)`.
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

    /// `AppKit.NSMenu.setAccessibilityOverflowButton(_:)`.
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

    /// `AppKit.NSMenu.setAccessibilityParent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityParent(_:)"))]
    pub fn set_accessibility_parent(&self, accessibility_parent: Option<&NsObject>) {
        let _ = accessibility_parent;
        match self.absent {}
    }

    /// `AppKit.NSMenu.accessibilityPlaceholderValue()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPlaceholderValue()")
    )]
    pub fn accessibility_placeholder_value(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityPlaceholderValue(_:)`.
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

    /// `AppKit.NSMenu.setAccessibilityPreviousContents(_:)`.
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
}
