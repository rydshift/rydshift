// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMenuItem {
    /// `AppKit.NSMenuItem.setAccessibilityIncrementButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityIncrementButton(_:)")
    )]
    pub fn set_accessibility_increment_button(
        &self,
        accessibility_increment_button: Option<&NsObject>,
    ) {
        let _ = accessibility_increment_button;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityTabs(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityTabs(_:)"))]
    pub fn set_accessibility_tabs(&self, accessibility_tabs: Option<&[&NsObject]>) {
        let _ = accessibility_tabs;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityHeader(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityHeader(_:)"))]
    pub fn set_accessibility_header(&self, accessibility_header: Option<&NsObject>) {
        let _ = accessibility_header;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityColumnCount()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityColumnCount()"))]
    pub fn accessibility_column_count(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityColumnCount(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityColumnCount(_:)")
    )]
    pub fn set_accessibility_column_count(&self, accessibility_column_count: isize) {
        let _ = accessibility_column_count;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityRowCount()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRowCount()"))]
    pub fn accessibility_row_count(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityRowCount(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityRowCount(_:)")
    )]
    pub fn set_accessibility_row_count(&self, accessibility_row_count: isize) {
        let _ = accessibility_row_count;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityIndex()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityIndex()"))]
    pub fn accessibility_index(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityIndex(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityIndex(_:)"))]
    pub fn set_accessibility_index(&self, accessibility_index: isize) {
        let _ = accessibility_index;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityColumns(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityColumns(_:)"))]
    pub fn set_accessibility_columns(&self, accessibility_columns: Option<&[&NsObject]>) {
        let _ = accessibility_columns;
        match self.absent {}
    }
}

impl NsMenuItem {
    /// `AppKit.NSMenuItem.setAccessibilityRows(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityRows(_:)"))]
    pub fn set_accessibility_rows(&self, accessibility_rows: Option<&[&NsObject]>) {
        let _ = accessibility_rows;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityVisibleRows(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityVisibleRows(_:)")
    )]
    pub fn set_accessibility_visible_rows(&self, accessibility_visible_rows: Option<&[&NsObject]>) {
        let _ = accessibility_visible_rows;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilitySelectedRows(_:)`.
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

    /// `AppKit.NSMenuItem.setAccessibilityVisibleColumns(_:)`.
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

    /// `AppKit.NSMenuItem.setAccessibilitySelectedColumns(_:)`.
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

    /// `AppKit.NSMenuItem.accessibilitySortDirection()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilitySortDirection()")
    )]
    pub fn accessibility_sort_direction(&self) -> NsAccessibilitySortDirection {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilitySortDirection(_:)`.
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

    /// `AppKit.NSMenuItem.setAccessibilityRowHeaderUIElements(_:)`.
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

    /// `AppKit.NSMenuItem.setAccessibilitySelectedCells(_:)`.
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

    /// `AppKit.NSMenuItem.setAccessibilityVisibleCells(_:)`.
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
}
