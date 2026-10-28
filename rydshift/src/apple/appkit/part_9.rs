// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilityElement {
    /// `AppKit.NSAccessibilityElement.setAccessibilityFrame(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityFrame(_:)"))]
    pub fn set_accessibility_frame(&self, accessibility_frame: CgRect) {
        let _ = accessibility_frame;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.isAccessibilityFocused()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityFocused()"))]
    pub fn is_accessibility_focused(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityFocused(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityFocused(_:)"))]
    pub fn set_accessibility_focused(&self, accessibility_focused: bool) {
        let _ = accessibility_focused;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.accessibilityActivationPoint()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityActivationPoint()")
    )]
    pub fn accessibility_activation_point(&self) -> CgPoint {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityActivationPoint(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityActivationPoint(_:)")
    )]
    pub fn set_accessibility_activation_point(&self, accessibility_activation_point: CgPoint) {
        let _ = accessibility_activation_point;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityTopLevelUIElement(_:)`.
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

    /// `AppKit.NSAccessibilityElement.accessibilityURL()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityURL()"))]
    pub fn accessibility_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityURL(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityURL(_:)"))]
    pub fn set_accessibility_url(&self, accessibility_url: Option<&Url>) {
        let _ = accessibility_url;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityValue(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityValue(_:)"))]
    pub fn set_accessibility_value(&self, accessibility_value: Option<&NsObject>) {
        let _ = accessibility_value;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.accessibilityValueDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityValueDescription()")
    )]
    pub fn accessibility_value_description(&self) -> Option<String> {
        match self.absent {}
    }
}

impl NsAccessibilityElement {
    /// `AppKit.NSAccessibilityElement.setAccessibilityValueDescription(_:)`.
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

    /// `AppKit.NSAccessibilityElement.setAccessibilityVisibleChildren(_:)`.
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

    /// `AppKit.NSAccessibilityElement.accessibilitySubrole()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilitySubrole()"))]
    pub fn accessibility_subrole(&self) -> Option<NsAccessibilitySubrole> {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilitySubrole(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilitySubrole(_:)"))]
    pub fn set_accessibility_subrole(
        &self,
        accessibility_subrole: Option<&NsAccessibilitySubrole>,
    ) {
        let _ = accessibility_subrole;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.accessibilityTitle()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityTitle()"))]
    pub fn accessibility_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityTitle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityTitle(_:)"))]
    pub fn set_accessibility_title(&self, accessibility_title: Option<&str>) {
        let _ = accessibility_title;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityTitleUIElement(_:)`.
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

    /// `AppKit.NSAccessibilityElement.setAccessibilityNextContents(_:)`.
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

    /// `AppKit.NSAccessibilityElement.accessibilityOrientation()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityOrientation()"))]
    pub fn accessibility_orientation(&self) -> NsAccessibilityOrientation {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityOrientation(_:)`.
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
}
