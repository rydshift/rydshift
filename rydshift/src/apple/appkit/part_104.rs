// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCell {
    /// `AppKit.NSCell.setAccessibilityRowHeaderUIElements(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityRowHeaderUIElements(_:)")
    )]
    pub fn set_accessibility_row_header_ui_elements(
        &self,
        accessibility_row_header_ui_elements: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_row_header_ui_elements;
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilitySelectedCells(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySelectedCells(_:)")
    )]
    pub fn set_accessibility_selected_cells(
        &self,
        accessibility_selected_cells: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_selected_cells;
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityVisibleCells(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityVisibleCells(_:)")
    )]
    pub fn set_accessibility_visible_cells(
        &self,
        accessibility_visible_cells: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_visible_cells;
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityColumnHeaderUIElements(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityColumnHeaderUIElements(_:)")
    )]
    pub fn set_accessibility_column_header_ui_elements(
        &self,
        accessibility_column_header_ui_elements: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_column_header_ui_elements;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityRowIndexRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRowIndexRange()")
    )]
    pub fn accessibility_row_index_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityRowIndexRange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityRowIndexRange(_:)")
    )]
    pub fn set_accessibility_row_index_range(&self, accessibility_row_index_range: NsRange) {
        let _ = accessibility_row_index_range;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityColumnIndexRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityColumnIndexRange()")
    )]
    pub fn accessibility_column_index_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityColumnIndexRange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityColumnIndexRange(_:)")
    )]
    pub fn set_accessibility_column_index_range(&self, accessibility_column_index_range: NsRange) {
        let _ = accessibility_column_index_range;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilityInsertionPointLineNumber()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityInsertionPointLineNumber()")
    )]
    pub fn accessibility_insertion_point_line_number(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityInsertionPointLineNumber(_:)`.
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
}

impl NsCell {
    /// `AppKit.NSCell.accessibilitySharedCharacterRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilitySharedCharacterRange()")
    )]
    pub fn accessibility_shared_character_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilitySharedCharacterRange(_:)`.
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

    /// `AppKit.NSCell.setAccessibilitySharedTextUIElements(_:)`.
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

    /// `AppKit.NSCell.accessibilityVisibleCharacterRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityVisibleCharacterRange()")
    )]
    pub fn accessibility_visible_character_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityVisibleCharacterRange(_:)`.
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

    /// `AppKit.NSCell.accessibilityNumberOfCharacters()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityNumberOfCharacters()")
    )]
    pub fn accessibility_number_of_characters(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilityNumberOfCharacters(_:)`.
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

    /// `AppKit.NSCell.accessibilitySelectedText()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilitySelectedText()"))]
    pub fn accessibility_selected_text(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSCell.setAccessibilitySelectedText(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySelectedText(_:)")
    )]
    pub fn set_accessibility_selected_text(&self, accessibility_selected_text: Option<&str>) {
        let _ = accessibility_selected_text;
        match self.absent {}
    }

    /// `AppKit.NSCell.accessibilitySelectedTextRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilitySelectedTextRange()")
    )]
    pub fn accessibility_selected_text_range(&self) -> NsRange {
        match self.absent {}
    }
}
