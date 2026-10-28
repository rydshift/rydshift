// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSliderAccessory {
    /// `AppKit.NSSliderAccessory.accessibilityPerformConfirm()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformConfirm()")
    )]
    pub fn accessibility_perform_confirm(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityPerformDecrement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformDecrement()")
    )]
    pub fn accessibility_perform_decrement(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityPerformDelete()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformDelete()")
    )]
    pub fn accessibility_perform_delete(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityPerformIncrement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformIncrement()")
    )]
    pub fn accessibility_perform_increment(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityPerformPick()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityPerformPick()"))]
    pub fn accessibility_perform_pick(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityPerformPress()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityPerformPress()"))]
    pub fn accessibility_perform_press(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityPerformRaise()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityPerformRaise()"))]
    pub fn accessibility_perform_raise(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityPerformShowAlternateUI()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformShowAlternateUI()")
    )]
    pub fn accessibility_perform_show_alternate_ui(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityPerformShowDefaultUI()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformShowDefaultUI()")
    )]
    pub fn accessibility_perform_show_default_ui(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityPerformShowMenu()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformShowMenu()")
    )]
    pub fn accessibility_perform_show_menu(&self) -> bool {
        match self.absent {}
    }
}

impl NsSliderAccessory {
    /// `AppKit.NSSliderAccessory.isAccessibilityElement()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityElement()"))]
    pub fn is_accessibility_element(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityElement(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityElement(_:)"))]
    pub fn set_accessibility_element(&self, accessibility_element: bool) {
        let _ = accessibility_element;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityFrame()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityFrame()"))]
    pub fn accessibility_frame(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityFrame(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityFrame(_:)"))]
    pub fn set_accessibility_frame(&self, accessibility_frame: CgRect) {
        let _ = accessibility_frame;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.isAccessibilityFocused()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityFocused()"))]
    pub fn is_accessibility_focused(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityFocused(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityFocused(_:)"))]
    pub fn set_accessibility_focused(&self, accessibility_focused: bool) {
        let _ = accessibility_focused;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityActivationPoint()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityActivationPoint()")
    )]
    pub fn accessibility_activation_point(&self) -> CgPoint {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityActivationPoint(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityActivationPoint(_:)")
    )]
    pub fn set_accessibility_activation_point(&self, accessibility_activation_point: CgPoint) {
        let _ = accessibility_activation_point;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityTopLevelUIElement(_:)`.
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

    /// `AppKit.NSSliderAccessory.accessibilityURL()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityURL()"))]
    pub fn accessibility_url(&self) -> Option<Url> {
        match self.absent {}
    }
}

impl NsSliderAccessory {
    /// `AppKit.NSSliderAccessory.setAccessibilityURL(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityURL(_:)"))]
    pub fn set_accessibility_url(&self, accessibility_url: Option<&Url>) {
        let _ = accessibility_url;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityValue(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityValue(_:)"))]
    pub fn set_accessibility_value(&self, accessibility_value: Option<&NsObject>) {
        let _ = accessibility_value;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityValueDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityValueDescription()")
    )]
    pub fn accessibility_value_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityValueDescription(_:)`.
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

    /// `AppKit.NSSliderAccessory.setAccessibilityVisibleChildren(_:)`.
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

    /// `AppKit.NSSliderAccessory.accessibilitySubrole()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilitySubrole()"))]
    pub fn accessibility_subrole(&self) -> Option<NsAccessibilitySubrole> {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilitySubrole(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilitySubrole(_:)"))]
    pub fn set_accessibility_subrole(
        &self,
        accessibility_subrole: Option<&NsAccessibilitySubrole>,
    ) {
        let _ = accessibility_subrole;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.accessibilityTitle()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityTitle()"))]
    pub fn accessibility_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityTitle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityTitle(_:)"))]
    pub fn set_accessibility_title(&self, accessibility_title: Option<&str>) {
        let _ = accessibility_title;
        match self.absent {}
    }

    /// `AppKit.NSSliderAccessory.setAccessibilityTitleUIElement(_:)`.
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
}
