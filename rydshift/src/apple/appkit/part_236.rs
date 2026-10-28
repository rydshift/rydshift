// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMenu {
    /// `AppKit.NSMenu.accessibilitySelectedTextRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilitySelectedTextRange()")
    )]
    pub fn accessibility_selected_text_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilitySelectedTextRange(_:)`.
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

    /// `AppKit.NSMenu.accessibilitySelectedTextRanges()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilitySelectedTextRanges()")
    )]
    pub fn accessibility_selected_text_ranges(&self) -> Option<Vec<NsValue>> {
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilitySelectedTextRanges(_:)`.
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

    /// `AppKit.NSMenu.setAccessibilityToolbarButton(_:)`.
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

    /// `AppKit.NSMenu.isAccessibilityModal()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityModal()"))]
    pub fn is_accessibility_modal(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityModal(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityModal(_:)"))]
    pub fn set_accessibility_modal(&self, accessibility_modal: bool) {
        let _ = accessibility_modal;
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityProxy(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityProxy(_:)"))]
    pub fn set_accessibility_proxy(&self, accessibility_proxy: Option<&NsObject>) {
        let _ = accessibility_proxy;
        match self.absent {}
    }

    /// `AppKit.NSMenu.isAccessibilityMain()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityMain()"))]
    pub fn is_accessibility_main(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityMain(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityMain(_:)"))]
    pub fn set_accessibility_main(&self, accessibility_main: bool) {
        let _ = accessibility_main;
        match self.absent {}
    }
}

impl NsMenu {
    /// `AppKit.NSMenu.setAccessibilityFullScreenButton(_:)`.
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

    /// `AppKit.NSMenu.setAccessibilityGrowArea(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityGrowArea(_:)")
    )]
    pub fn set_accessibility_grow_area(&self, accessibility_grow_area: Option<&NsObject>) {
        let _ = accessibility_grow_area;
        match self.absent {}
    }

    /// `AppKit.NSMenu.accessibilityDocument()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityDocument()"))]
    pub fn accessibility_document(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityDocument(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDocument(_:)")
    )]
    pub fn set_accessibility_document(&self, accessibility_document: Option<&str>) {
        let _ = accessibility_document;
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityDefaultButton(_:)`.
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

    /// `AppKit.NSMenu.setAccessibilityCloseButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCloseButton(_:)")
    )]
    pub fn set_accessibility_close_button(&self, accessibility_close_button: Option<&NsObject>) {
        let _ = accessibility_close_button;
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityZoomButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityZoomButton(_:)")
    )]
    pub fn set_accessibility_zoom_button(&self, accessibility_zoom_button: Option<&NsObject>) {
        let _ = accessibility_zoom_button;
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityMinimizeButton(_:)`.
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

    /// `AppKit.NSMenu.isAccessibilityMinimized()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityMinimized()"))]
    pub fn is_accessibility_minimized(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityMinimized(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMinimized(_:)")
    )]
    pub fn set_accessibility_minimized(&self, accessibility_minimized: bool) {
        let _ = accessibility_minimized;
        match self.absent {}
    }
}

impl NsMenu {
    /// `AppKit.NSMenu.accessibilityCustomActions()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityCustomActions()")
    )]
    pub fn accessibility_custom_actions(&self) -> Option<Vec<NsAccessibilityCustomAction>> {
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityCustomActions(_:)`.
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

    /// `AppKit.NSMenu.appearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearance"))]
    pub fn appearance(&self) -> Option<NsAppearance> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.appearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearance", set))]
    pub fn set_appearance(&self, value: Option<&NsAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.effectiveAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "effectiveAppearance"))]
    pub fn effective_appearance(&self) -> NsAppearance {
        match self.absent {}
    }

    /// `AppKit.NSMenu.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> Option<NsUserInterfaceItemIdentifier> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&self, value: Option<&NsUserInterfaceItemIdentifier>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}
