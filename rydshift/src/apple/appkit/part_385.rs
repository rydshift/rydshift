// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTableView {
    /// `AppKit.NSTableView.columnAutoresizingStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "columnAutoresizingStyle"))]
    pub fn column_autoresizing_style(&self) -> NsTableViewColumnAutoresizingStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.columnAutoresizingStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "columnAutoresizingStyle", set)
    )]
    pub fn set_column_autoresizing_style(&self, value: NsTableViewColumnAutoresizingStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.gridStyleMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gridStyleMask"))]
    pub fn grid_style_mask(&self) -> NsTableViewGridLineStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.gridStyleMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gridStyleMask", set))]
    pub fn set_grid_style_mask(&self, value: &NsTableViewGridLineStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.intercellSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intercellSpacing"))]
    pub fn intercell_spacing(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.intercellSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intercellSpacing", set))]
    pub fn set_intercell_spacing(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.usesAlternatingRowBackgroundColors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesAlternatingRowBackgroundColors")
    )]
    pub fn uses_alternating_row_background_colors(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.usesAlternatingRowBackgroundColors`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesAlternatingRowBackgroundColors", set)
    )]
    pub fn set_uses_alternating_row_background_colors(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }
}

impl NsTableView {
    /// `AppKit.NSTableView.gridColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gridColor"))]
    pub fn grid_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.gridColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gridColor", set))]
    pub fn set_grid_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.rowSizeStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowSizeStyle"))]
    pub fn row_size_style(&self) -> NsTableViewRowSizeStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.rowSizeStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowSizeStyle", set))]
    pub fn set_row_size_style(&self, value: NsTableViewRowSizeStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.effectiveRowSizeStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "effectiveRowSizeStyle"))]
    pub fn effective_row_size_style(&self) -> NsTableViewRowSizeStyle {
        match self.absent {}
    }

    /// `AppKit.NSTableView.rowHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowHeight"))]
    pub fn row_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.rowHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowHeight", set))]
    pub fn set_row_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.noteHeightOfRows(withIndexesChanged:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "noteHeightOfRows(withIndexesChanged:)")
    )]
    pub fn note_height_of_rows(&self, index_set: &IndexSet) {
        let _ = index_set;
        match self.absent {}
    }

    /// `AppKit.NSTableView.tableColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tableColumns"))]
    pub fn table_columns(&self) -> Vec<NsTableColumn> {
        match self.absent {}
    }

    /// `AppKit.NSTableView.numberOfColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfColumns"))]
    pub fn number_of_columns(&self) -> isize {
        match self.absent {}
    }
}

impl NsTableView {
    /// `AppKit.NSTableView.numberOfRows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfRows"))]
    pub fn number_of_rows(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTableView.addTableColumn(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addTableColumn(_:)"))]
    pub fn add_table_column(&self, table_column: &NsTableColumn) {
        let _ = table_column;
        match self.absent {}
    }

    /// `AppKit.NSTableView.removeTableColumn(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeTableColumn(_:)"))]
    pub fn remove_table_column(&self, table_column: &NsTableColumn) {
        let _ = table_column;
        match self.absent {}
    }

    /// `AppKit.NSTableView.moveColumn(_:toColumn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveColumn(_:toColumn:)"))]
    pub fn move_column(&self, old_index: isize, new_index: isize) {
        let _ = (old_index, new_index);
        match self.absent {}
    }

    /// `AppKit.NSTableView.column(withIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "column(withIdentifier:)"))]
    pub fn column_with_identifier(&self, identifier: &NsUserInterfaceItemIdentifier) -> isize {
        let _ = identifier;
        match self.absent {}
    }

    /// `AppKit.NSTableView.tableColumn(withIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableColumn(withIdentifier:)")
    )]
    pub fn table_column(
        &self,
        identifier: &NsUserInterfaceItemIdentifier,
    ) -> Option<NsTableColumn> {
        let _ = identifier;
        match self.absent {}
    }

    /// `AppKit.NSTableView.tile()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tile()"))]
    pub fn tile(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTableView.sizeToFit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeToFit()"))]
    pub fn size_to_fit(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTableView.sizeLastColumnToFit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeLastColumnToFit()"))]
    pub fn size_last_column_to_fit(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTableView.scrollRowToVisible(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollRowToVisible(_:)"))]
    pub fn scroll_row_to_visible(&self, row: isize) {
        let _ = row;
        match self.absent {}
    }
}
