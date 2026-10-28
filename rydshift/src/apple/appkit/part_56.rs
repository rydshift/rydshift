// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplication {
    /// `AppKit.NSApplication.setAccessibilityNumberOfCharacters(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityNumberOfCharacters(_:)")
    )]
    pub fn set_accessibility_number_of_characters(
        &self,
        accessibility_number_of_characters: isize,
    ) {
        let _ = accessibility_number_of_characters;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilitySelectedText()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilitySelectedText()"))]
    pub fn accessibility_selected_text(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilitySelectedText(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySelectedText(_:)")
    )]
    pub fn set_accessibility_selected_text(&self, accessibility_selected_text: Option<&str>) {
        let _ = accessibility_selected_text;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilitySelectedTextRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilitySelectedTextRange()")
    )]
    pub fn accessibility_selected_text_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilitySelectedTextRange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySelectedTextRange(_:)")
    )]
    pub fn set_accessibility_selected_text_range(
        &self,
        accessibility_selected_text_range: NsRange,
    ) {
        let _ = accessibility_selected_text_range;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilitySelectedTextRanges()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilitySelectedTextRanges()")
    )]
    pub fn accessibility_selected_text_ranges(&self) -> Option<Vec<NsValue>> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilitySelectedTextRanges(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySelectedTextRanges(_:)")
    )]
    pub fn set_accessibility_selected_text_ranges(
        &self,
        accessibility_selected_text_ranges: Option<&[&NsValue]>,
    ) {
        let _ = accessibility_selected_text_ranges;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityToolbarButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityToolbarButton(_:)")
    )]
    pub fn set_accessibility_toolbar_button(
        &self,
        accessibility_toolbar_button: Option<&NsObject>,
    ) {
        let _ = accessibility_toolbar_button;
        match self.absent {}
    }

    /// `AppKit.NSApplication.isAccessibilityModal()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityModal()"))]
    pub fn is_accessibility_modal(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityModal(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityModal(_:)"))]
    pub fn set_accessibility_modal(&self, accessibility_modal: bool) {
        let _ = accessibility_modal;
        match self.absent {}
    }
}

impl NsApplication {
    /// `AppKit.NSApplication.setAccessibilityProxy(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityProxy(_:)"))]
    pub fn set_accessibility_proxy(&self, accessibility_proxy: Option<&NsObject>) {
        let _ = accessibility_proxy;
        match self.absent {}
    }

    /// `AppKit.NSApplication.isAccessibilityMain()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityMain()"))]
    pub fn is_accessibility_main(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityMain(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityMain(_:)"))]
    pub fn set_accessibility_main(&self, accessibility_main: bool) {
        let _ = accessibility_main;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityFullScreenButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityFullScreenButton(_:)")
    )]
    pub fn set_accessibility_full_screen_button(
        &self,
        accessibility_full_screen_button: Option<&NsObject>,
    ) {
        let _ = accessibility_full_screen_button;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityGrowArea(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityGrowArea(_:)")
    )]
    pub fn set_accessibility_grow_area(&self, accessibility_grow_area: Option<&NsObject>) {
        let _ = accessibility_grow_area;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityDocument()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityDocument()"))]
    pub fn accessibility_document(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityDocument(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDocument(_:)")
    )]
    pub fn set_accessibility_document(&self, accessibility_document: Option<&str>) {
        let _ = accessibility_document;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityDefaultButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDefaultButton(_:)")
    )]
    pub fn set_accessibility_default_button(
        &self,
        accessibility_default_button: Option<&NsObject>,
    ) {
        let _ = accessibility_default_button;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityCloseButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCloseButton(_:)")
    )]
    pub fn set_accessibility_close_button(&self, accessibility_close_button: Option<&NsObject>) {
        let _ = accessibility_close_button;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityZoomButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityZoomButton(_:)")
    )]
    pub fn set_accessibility_zoom_button(&self, accessibility_zoom_button: Option<&NsObject>) {
        let _ = accessibility_zoom_button;
        match self.absent {}
    }
}

impl NsApplication {
    /// `AppKit.NSApplication.setAccessibilityMinimizeButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMinimizeButton(_:)")
    )]
    pub fn set_accessibility_minimize_button(
        &self,
        accessibility_minimize_button: Option<&NsObject>,
    ) {
        let _ = accessibility_minimize_button;
        match self.absent {}
    }

    /// `AppKit.NSApplication.isAccessibilityMinimized()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityMinimized()"))]
    pub fn is_accessibility_minimized(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityMinimized(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMinimized(_:)")
    )]
    pub fn set_accessibility_minimized(&self, accessibility_minimized: bool) {
        let _ = accessibility_minimized;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityCustomActions()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityCustomActions()")
    )]
    pub fn accessibility_custom_actions(&self) -> Option<Vec<NsAccessibilityCustomAction>> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityCustomActions(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCustomActions(_:)")
    )]
    pub fn set_accessibility_custom_actions(
        &self,
        accessibility_custom_actions: Option<&[&NsAccessibilityCustomAction]>,
    ) {
        let _ = accessibility_custom_actions;
        match self.absent {}
    }

    /// `AppKit.NSApplication.validateMenuItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateMenuItem(_:)"))]
    pub fn validate_menu_item(&self, menu_item: &NsMenuItem) -> bool {
        let _ = menu_item;
        match self.absent {}
    }

    /// `AppKit.NSApplication.validateUserInterfaceItem(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "validateUserInterfaceItem(_:)")
    )]
    pub fn validate_user_interface_item(&self, item: &AnyNsValidatedUserInterfaceItem) -> bool {
        let _ = item;
        match self.absent {}
    }
}
