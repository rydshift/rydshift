// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplication {
    /// `AppKit.NSApplication.accessibilityColumnCount()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityColumnCount()"))]
    pub fn accessibility_column_count(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityColumnCount(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityColumnCount(_:)")
    )]
    pub fn set_accessibility_column_count(&self, accessibility_column_count: isize) {
        let _ = accessibility_column_count;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityRowCount()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRowCount()"))]
    pub fn accessibility_row_count(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityRowCount(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityRowCount(_:)")
    )]
    pub fn set_accessibility_row_count(&self, accessibility_row_count: isize) {
        let _ = accessibility_row_count;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityIndex()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityIndex()"))]
    pub fn accessibility_index(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityIndex(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityIndex(_:)"))]
    pub fn set_accessibility_index(&self, accessibility_index: isize) {
        let _ = accessibility_index;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityColumns(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityColumns(_:)"))]
    pub fn set_accessibility_columns(&self, accessibility_columns: Option<&[&NsObject]>) {
        let _ = accessibility_columns;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityRows(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityRows(_:)"))]
    pub fn set_accessibility_rows(&self, accessibility_rows: Option<&[&NsObject]>) {
        let _ = accessibility_rows;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityVisibleRows(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityVisibleRows(_:)")
    )]
    pub fn set_accessibility_visible_rows(&self, accessibility_visible_rows: Option<&[&NsObject]>) {
        let _ = accessibility_visible_rows;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilitySelectedRows(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySelectedRows(_:)")
    )]
    pub fn set_accessibility_selected_rows(
        &self,
        accessibility_selected_rows: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_selected_rows;
        match self.absent {}
    }
}

impl NsApplication {
    /// `AppKit.NSApplication.setAccessibilityVisibleColumns(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityVisibleColumns(_:)")
    )]
    pub fn set_accessibility_visible_columns(
        &self,
        accessibility_visible_columns: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_visible_columns;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilitySelectedColumns(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySelectedColumns(_:)")
    )]
    pub fn set_accessibility_selected_columns(
        &self,
        accessibility_selected_columns: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_selected_columns;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilitySortDirection()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilitySortDirection()")
    )]
    pub fn accessibility_sort_direction(&self) -> NsAccessibilitySortDirection {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilitySortDirection(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilitySortDirection(_:)")
    )]
    pub fn set_accessibility_sort_direction(
        &self,
        accessibility_sort_direction: NsAccessibilitySortDirection,
    ) {
        let _ = accessibility_sort_direction;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityRowHeaderUIElements(_:)`.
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

    /// `AppKit.NSApplication.setAccessibilitySelectedCells(_:)`.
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

    /// `AppKit.NSApplication.setAccessibilityVisibleCells(_:)`.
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

    /// `AppKit.NSApplication.setAccessibilityColumnHeaderUIElements(_:)`.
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

    /// `AppKit.NSApplication.accessibilityRowIndexRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRowIndexRange()")
    )]
    pub fn accessibility_row_index_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityRowIndexRange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityRowIndexRange(_:)")
    )]
    pub fn set_accessibility_row_index_range(&self, accessibility_row_index_range: NsRange) {
        let _ = accessibility_row_index_range;
        match self.absent {}
    }
}
