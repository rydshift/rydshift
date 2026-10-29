// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplication {
    /// `AppKit.NSApplication.accessibilityColumnIndexRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityColumnIndexRange()")
    )]
    pub fn accessibility_column_index_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityColumnIndexRange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityColumnIndexRange(_:)")
    )]
    pub fn set_accessibility_column_index_range(&self, accessibility_column_index_range: NsRange) {
        let _ = accessibility_column_index_range;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityInsertionPointLineNumber()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityInsertionPointLineNumber()")
    )]
    pub fn accessibility_insertion_point_line_number(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityInsertionPointLineNumber(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityInsertionPointLineNumber(_:)")
    )]
    pub fn set_accessibility_insertion_point_line_number(
        &self,
        accessibility_insertion_point_line_number: isize,
    ) {
        let _ = accessibility_insertion_point_line_number;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilitySharedCharacterRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilitySharedCharacterRange()")
    )]
    pub fn accessibility_shared_character_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilitySharedCharacterRange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySharedCharacterRange(_:)")
    )]
    pub fn set_accessibility_shared_character_range(
        &self,
        accessibility_shared_character_range: NsRange,
    ) {
        let _ = accessibility_shared_character_range;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilitySharedTextUIElements(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySharedTextUIElements(_:)")
    )]
    pub fn set_accessibility_shared_text_ui_elements(
        &self,
        accessibility_shared_text_ui_elements: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_shared_text_ui_elements;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityVisibleCharacterRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityVisibleCharacterRange()")
    )]
    pub fn accessibility_visible_character_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityVisibleCharacterRange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityVisibleCharacterRange(_:)")
    )]
    pub fn set_accessibility_visible_character_range(
        &self,
        accessibility_visible_character_range: NsRange,
    ) {
        let _ = accessibility_visible_character_range;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityNumberOfCharacters()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityNumberOfCharacters()")
    )]
    pub fn accessibility_number_of_characters(&self) -> isize {
        match self.absent {}
    }
}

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
