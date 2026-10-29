// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsBrowser {
    /// `AppKit.NSBrowser.clickedRow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clickedRow"))]
    pub fn clicked_row(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSBrowser.selectedColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedColumn"))]
    pub fn selected_column(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSBrowser.selectedCells`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedCells"))]
    pub fn selected_cells(&self) -> Option<Vec<NsCell>> {
        match self.absent {}
    }

    /// `AppKit.NSBrowser.selectRow(_:inColumn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectRow(_:inColumn:)"))]
    pub fn select_row(&self, row: isize, column: isize) {
        let _ = (row, column);
        match self.absent {}
    }

    /// `AppKit.NSBrowser.selectedRow(inColumn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectedRow(inColumn:)"))]
    pub fn selected_row(&self, column: isize) -> isize {
        let _ = column;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.selectionIndexPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionIndexPath"))]
    pub fn selection_index_path(&self) -> Option<IndexPath> {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.selectionIndexPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionIndexPath", set))]
    pub fn set_selection_index_path(&self, value: Option<&IndexPath>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.selectionIndexPaths`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionIndexPaths"))]
    pub fn selection_index_paths(&self) -> Vec<IndexPath> {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.selectionIndexPaths`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionIndexPaths", set))]
    pub fn set_selection_index_paths(&self, value: &[&IndexPath]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.selectRowIndexes(_:inColumn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "selectRowIndexes(_:inColumn:)")
    )]
    pub fn select_row_indexes(&self, indexes: &IndexSet, column: isize) {
        let _ = (indexes, column);
        match self.absent {}
    }
}

impl NsBrowser {
    /// `AppKit.NSBrowser.selectedRowIndexes(inColumn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "selectedRowIndexes(inColumn:)")
    )]
    pub fn selected_row_indexes(&self, column: isize) -> Option<IndexSet> {
        let _ = column;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.reloadColumn(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadColumn(_:)"))]
    pub fn reload_column(&self, column: isize) {
        let _ = column;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.validateVisibleColumns()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateVisibleColumns()"))]
    pub fn validate_visible_columns(&self) {
        match self.absent {}
    }

    /// `AppKit.NSBrowser.scrollColumnsRight(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollColumnsRight(by:)"))]
    pub fn scroll_columns_right(&self, shift_amount: isize) {
        let _ = shift_amount;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.scrollColumnsLeft(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollColumnsLeft(by:)"))]
    pub fn scroll_columns_left(&self, shift_amount: isize) {
        let _ = shift_amount;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.scrollColumnToVisible(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollColumnToVisible(_:)"))]
    pub fn scroll_column_to_visible(&self, column: isize) {
        let _ = column;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.lastColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastColumn"))]
    pub fn last_column(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.lastColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastColumn", set))]
    pub fn set_last_column(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.addColumn()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addColumn()"))]
    pub fn add_column(&self) {
        match self.absent {}
    }

    /// `AppKit.NSBrowser.numberOfVisibleColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfVisibleColumns"))]
    pub fn number_of_visible_columns(&self) -> isize {
        match self.absent {}
    }
}

impl NsBrowser {
    /// `AppKit.NSBrowser.firstVisibleColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstVisibleColumn"))]
    pub fn first_visible_column(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSBrowser.lastVisibleColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastVisibleColumn"))]
    pub fn last_visible_column(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSBrowser.selectAll(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectAll(_:)"))]
    pub fn select_all(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.tile()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tile()"))]
    pub fn tile(&self) {
        match self.absent {}
    }

    /// `AppKit.NSBrowser.doClick(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "doClick(_:)"))]
    pub fn do_click(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.doDoubleClick(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "doDoubleClick(_:)"))]
    pub fn do_double_click(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.sendAction()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sendAction()"))]
    pub fn send_action(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSBrowser.titleFrame(ofColumn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "titleFrame(ofColumn:)"))]
    pub fn title_frame(&self, column: isize) -> CgRect {
        let _ = column;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.drawTitle(ofColumn:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawTitle(ofColumn:in:)"))]
    pub fn draw_title(&self, column: isize, rect: CgRect) {
        let _ = (column, rect);
        match self.absent {}
    }

    /// `AppKit.NSBrowser.titleHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleHeight"))]
    pub fn title_height(&self) -> f64 {
        match self.absent {}
    }
}
