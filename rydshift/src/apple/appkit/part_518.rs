// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
    /// `AppKit.NSView.setAccessibilityColumnCount(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityColumnCount(_:)")
    )]
    pub fn set_accessibility_column_count(&self, accessibility_column_count: isize) {
        let _ = accessibility_column_count;
        match self.absent {}
    }

    /// `AppKit.NSView.accessibilityRowCount()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRowCount()"))]
    pub fn accessibility_row_count(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityRowCount(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityRowCount(_:)")
    )]
    pub fn set_accessibility_row_count(&self, accessibility_row_count: isize) {
        let _ = accessibility_row_count;
        match self.absent {}
    }

    /// `AppKit.NSView.accessibilityIndex()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityIndex()"))]
    pub fn accessibility_index(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityIndex(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityIndex(_:)"))]
    pub fn set_accessibility_index(&self, accessibility_index: isize) {
        let _ = accessibility_index;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityColumns(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityColumns(_:)"))]
    pub fn set_accessibility_columns(&self, accessibility_columns: Option<&[&NsObject]>) {
        let _ = accessibility_columns;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityRows(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityRows(_:)"))]
    pub fn set_accessibility_rows(&self, accessibility_rows: Option<&[&NsObject]>) {
        let _ = accessibility_rows;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityVisibleRows(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityVisibleRows(_:)")
    )]
    pub fn set_accessibility_visible_rows(&self, accessibility_visible_rows: Option<&[&NsObject]>) {
        let _ = accessibility_visible_rows;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilitySelectedRows(_:)`.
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

    /// `AppKit.NSView.setAccessibilityVisibleColumns(_:)`.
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
}

impl NsView {
    /// `AppKit.NSView.setAccessibilitySelectedColumns(_:)`.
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

    /// `AppKit.NSView.accessibilitySortDirection()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilitySortDirection()")
    )]
    pub fn accessibility_sort_direction(&self) -> NsAccessibilitySortDirection {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilitySortDirection(_:)`.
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

    /// `AppKit.NSView.setAccessibilityRowHeaderUIElements(_:)`.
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

    /// `AppKit.NSView.setAccessibilitySelectedCells(_:)`.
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

    /// `AppKit.NSView.setAccessibilityVisibleCells(_:)`.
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

    /// `AppKit.NSView.setAccessibilityColumnHeaderUIElements(_:)`.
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

    /// `AppKit.NSView.accessibilityRowIndexRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRowIndexRange()")
    )]
    pub fn accessibility_row_index_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityRowIndexRange(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityRowIndexRange(_:)")
    )]
    pub fn set_accessibility_row_index_range(&self, accessibility_row_index_range: NsRange) {
        let _ = accessibility_row_index_range;
        match self.absent {}
    }

    /// `AppKit.NSView.accessibilityColumnIndexRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityColumnIndexRange()")
    )]
    pub fn accessibility_column_index_range(&self) -> NsRange {
        match self.absent {}
    }
}
