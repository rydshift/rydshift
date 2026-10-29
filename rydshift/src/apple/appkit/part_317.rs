// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPopover {
    /// `AppKit.NSPopover.accessibilityNumberOfCharacters()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityNumberOfCharacters()")
    )]
    pub fn accessibility_number_of_characters(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityNumberOfCharacters(_:)`.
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

    /// `AppKit.NSPopover.accessibilitySelectedText()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilitySelectedText()"))]
    pub fn accessibility_selected_text(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilitySelectedText(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySelectedText(_:)")
    )]
    pub fn set_accessibility_selected_text(&self, accessibility_selected_text: Option<&str>) {
        let _ = accessibility_selected_text;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilitySelectedTextRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilitySelectedTextRange()")
    )]
    pub fn accessibility_selected_text_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilitySelectedTextRange(_:)`.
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

    /// `AppKit.NSPopover.accessibilitySelectedTextRanges()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilitySelectedTextRanges()")
    )]
    pub fn accessibility_selected_text_ranges(&self) -> Option<Vec<NsValue>> {
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilitySelectedTextRanges(_:)`.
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

    /// `AppKit.NSPopover.setAccessibilityToolbarButton(_:)`.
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

    /// `AppKit.NSPopover.isAccessibilityModal()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityModal()"))]
    pub fn is_accessibility_modal(&self) -> bool {
        match self.absent {}
    }
}

impl NsPopover {
    /// `AppKit.NSPopover.setAccessibilityModal(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityModal(_:)"))]
    pub fn set_accessibility_modal(&self, accessibility_modal: bool) {
        let _ = accessibility_modal;
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityProxy(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityProxy(_:)"))]
    pub fn set_accessibility_proxy(&self, accessibility_proxy: Option<&NsObject>) {
        let _ = accessibility_proxy;
        match self.absent {}
    }

    /// `AppKit.NSPopover.isAccessibilityMain()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityMain()"))]
    pub fn is_accessibility_main(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityMain(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityMain(_:)"))]
    pub fn set_accessibility_main(&self, accessibility_main: bool) {
        let _ = accessibility_main;
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityFullScreenButton(_:)`.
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

    /// `AppKit.NSPopover.setAccessibilityGrowArea(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityGrowArea(_:)")
    )]
    pub fn set_accessibility_grow_area(&self, accessibility_grow_area: Option<&NsObject>) {
        let _ = accessibility_grow_area;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityDocument()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityDocument()"))]
    pub fn accessibility_document(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityDocument(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDocument(_:)")
    )]
    pub fn set_accessibility_document(&self, accessibility_document: Option<&str>) {
        let _ = accessibility_document;
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityDefaultButton(_:)`.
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

    /// `AppKit.NSPopover.setAccessibilityCloseButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCloseButton(_:)")
    )]
    pub fn set_accessibility_close_button(&self, accessibility_close_button: Option<&NsObject>) {
        let _ = accessibility_close_button;
        match self.absent {}
    }
}

impl NsPopover {
    /// `AppKit.NSPopover.setAccessibilityZoomButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityZoomButton(_:)")
    )]
    pub fn set_accessibility_zoom_button(&self, accessibility_zoom_button: Option<&NsObject>) {
        let _ = accessibility_zoom_button;
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityMinimizeButton(_:)`.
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

    /// `AppKit.NSPopover.isAccessibilityMinimized()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityMinimized()"))]
    pub fn is_accessibility_minimized(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityMinimized(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMinimized(_:)")
    )]
    pub fn set_accessibility_minimized(&self, accessibility_minimized: bool) {
        let _ = accessibility_minimized;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityCustomActions()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityCustomActions()")
    )]
    pub fn accessibility_custom_actions(&self) -> Option<Vec<NsAccessibilityCustomAction>> {
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityCustomActions(_:)`.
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
}

/// `AppKit.NSPopover.Behavior`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSPopover.Behavior"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPopoverBehavior(pub isize);
