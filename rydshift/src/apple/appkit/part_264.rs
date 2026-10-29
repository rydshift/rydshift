// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMenuItem {
    /// `AppKit.NSMenuItem.accessibilityRTF(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRTF(for:)"))]
    pub fn accessibility_rtf(&self, range: NsRange) -> Option<Vec<u8>> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityStyleRange(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityStyleRange(for:)")
    )]
    pub fn accessibility_style_range(&self, index: isize) -> NsRange {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityLine(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLine(for:)"))]
    pub fn accessibility_line(&self, index: isize) -> isize {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformCancel()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformCancel()")
    )]
    pub fn accessibility_perform_cancel(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformConfirm()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformConfirm()")
    )]
    pub fn accessibility_perform_confirm(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformDecrement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformDecrement()")
    )]
    pub fn accessibility_perform_decrement(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformDelete()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformDelete()")
    )]
    pub fn accessibility_perform_delete(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformIncrement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformIncrement()")
    )]
    pub fn accessibility_perform_increment(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformPick()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityPerformPick()"))]
    pub fn accessibility_perform_pick(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformPress()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityPerformPress()"))]
    pub fn accessibility_perform_press(&self) -> bool {
        match self.absent {}
    }
}

impl NsMenuItem {
    /// `AppKit.NSMenuItem.accessibilityPerformRaise()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityPerformRaise()"))]
    pub fn accessibility_perform_raise(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformShowAlternateUI()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformShowAlternateUI()")
    )]
    pub fn accessibility_perform_show_alternate_ui(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformShowDefaultUI()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformShowDefaultUI()")
    )]
    pub fn accessibility_perform_show_default_ui(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityPerformShowMenu()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformShowMenu()")
    )]
    pub fn accessibility_perform_show_menu(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.isAccessibilityElement()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityElement()"))]
    pub fn is_accessibility_element(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityElement(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityElement(_:)"))]
    pub fn set_accessibility_element(&self, accessibility_element: bool) {
        let _ = accessibility_element;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityFrame()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityFrame()"))]
    pub fn accessibility_frame(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityFrame(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityFrame(_:)"))]
    pub fn set_accessibility_frame(&self, accessibility_frame: CgRect) {
        let _ = accessibility_frame;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.isAccessibilityFocused()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityFocused()"))]
    pub fn is_accessibility_focused(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityFocused(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityFocused(_:)"))]
    pub fn set_accessibility_focused(&self, accessibility_focused: bool) {
        let _ = accessibility_focused;
        match self.absent {}
    }
}

impl NsMenuItem {
    /// `AppKit.NSMenuItem.accessibilityActivationPoint()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityActivationPoint()")
    )]
    pub fn accessibility_activation_point(&self) -> CgPoint {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityActivationPoint(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityActivationPoint(_:)")
    )]
    pub fn set_accessibility_activation_point(&self, accessibility_activation_point: CgPoint) {
        let _ = accessibility_activation_point;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityTopLevelUIElement(_:)`.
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

    /// `AppKit.NSMenuItem.accessibilityURL()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityURL()"))]
    pub fn accessibility_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityURL(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityURL(_:)"))]
    pub fn set_accessibility_url(&self, accessibility_url: Option<&Url>) {
        let _ = accessibility_url;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityValue(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityValue(_:)"))]
    pub fn set_accessibility_value(&self, accessibility_value: Option<&NsObject>) {
        let _ = accessibility_value;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityValueDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityValueDescription()")
    )]
    pub fn accessibility_value_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityValueDescription(_:)`.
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

    /// `AppKit.NSMenuItem.setAccessibilityVisibleChildren(_:)`.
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

    /// `AppKit.NSMenuItem.accessibilitySubrole()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilitySubrole()"))]
    pub fn accessibility_subrole(&self) -> Option<NsAccessibilitySubrole> {
        match self.absent {}
    }
}
