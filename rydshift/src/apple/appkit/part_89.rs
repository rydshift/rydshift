// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCell {
    /// `AppKit.NSCell.accessibilityHelp()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityHelp()"))]
    pub fn accessibility_help(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityHelp(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityHelp(_:)"))]
    pub fn set_accessibility_help(&self, accessibility_help: Option<&str>) {
        let _ = accessibility_help;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityFilename()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityFilename()"))]
    pub fn accessibility_filename(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityFilename(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityFilename(_:)")
    )]
    pub fn set_accessibility_filename(&self, accessibility_filename: Option<&str>) {
        let _ = accessibility_filename;
        match self.absent {}
    }

    /// `AppKit.NSCell.isAccessibilityExpanded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityExpanded()"))]
    pub fn is_accessibility_expanded(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityExpanded(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityExpanded(_:)")
    )]
    pub fn set_accessibility_expanded(&self, accessibility_expanded: bool) {
        let _ = accessibility_expanded;
        match self.absent {}
    }

    /// `AppKit.NSCell.isAccessibilityEdited()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityEdited()"))]
    pub fn is_accessibility_edited(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityEdited(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityEdited(_:)"))]
    pub fn set_accessibility_edited(&self, accessibility_edited: bool) {
        let _ = accessibility_edited;
        match self.absent {}
    }

    /// `AppKit.NSCell.isAccessibilityEnabled()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityEnabled()"))]
    pub fn is_accessibility_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityEnabled(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityEnabled(_:)"))]
    pub fn set_accessibility_enabled(&self, accessibility_enabled: bool) {
        let _ = accessibility_enabled;
        match self.absent {}
    }
}

impl NsCell {
    /// `AppKit.NSCell.setAccessibilityChildren(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityChildren(_:)")
    )]
    pub fn set_accessibility_children(&self, accessibility_children: Option<&[&NsObject]>) {
        let _ = accessibility_children;
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityClearButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityClearButton(_:)")
    )]
    pub fn set_accessibility_clear_button(&self, accessibility_clear_button: Option<&NsObject>) {
        let _ = accessibility_clear_button;
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityCancelButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCancelButton(_:)")
    )]
    pub fn set_accessibility_cancel_button(&self, accessibility_cancel_button: Option<&NsObject>) {
        let _ = accessibility_cancel_button;
        match self.absent {}
    }

    /// `AppKit.NSCell.isAccessibilityProtectedContent()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isAccessibilityProtectedContent()")
    )]
    pub fn is_accessibility_protected_content(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityProtectedContent(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityProtectedContent(_:)")
    )]
    pub fn set_accessibility_protected_content(&self, accessibility_protected_content: bool) {
        let _ = accessibility_protected_content;
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityContents(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityContents(_:)")
    )]
    pub fn set_accessibility_contents(&self, accessibility_contents: Option<&[&NsObject]>) {
        let _ = accessibility_contents;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityLabel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabel()"))]
    pub fn accessibility_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityLabel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityLabel(_:)"))]
    pub fn set_accessibility_label(&self, accessibility_label: Option<&str>) {
        let _ = accessibility_label;
        match self.absent {}
    }

    /// `AppKit.NSCell.isAccessibilityAlternateUIVisible()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isAccessibilityAlternateUIVisible()")
    )]
    pub fn is_accessibility_alternate_ui_visible(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityAlternateUIVisible(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityAlternateUIVisible(_:)")
    )]
    pub fn set_accessibility_alternate_ui_visible(&self, accessibility_alternate_ui_visible: bool) {
        let _ = accessibility_alternate_ui_visible;
        match self.absent {}
    }
}
