// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsBrowser {
    /// `AppKit.NSBrowser.allowsEmptySelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsEmptySelection"))]
    pub fn allows_empty_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.allowsEmptySelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsEmptySelection", set))]
    pub fn set_allows_empty_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.takesTitleFromPreviousColumn`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "takesTitleFromPreviousColumn")
    )]
    pub fn takes_title_from_previous_column(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.takesTitleFromPreviousColumn`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "takesTitleFromPreviousColumn", set)
    )]
    pub fn set_takes_title_from_previous_column(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.sendsActionOnArrowKeys`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sendsActionOnArrowKeys"))]
    pub fn sends_action_on_arrow_keys(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.sendsActionOnArrowKeys`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sendsActionOnArrowKeys", set)
    )]
    pub fn set_sends_action_on_arrow_keys(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.indexPath(forColumn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexPath(forColumn:)"))]
    pub fn index_path(&self, column: isize) -> IndexPath {
        let _ = column;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.isLeafItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isLeafItem(_:)"))]
    pub fn is_leaf_item(&self, item: Option<&NsObject>) -> bool {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.reloadData(forRowIndexes:inColumn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "reloadData(forRowIndexes:inColumn:)")
    )]
    pub fn reload_data(&self, row_indexes: &IndexSet, column: isize) {
        let _ = (row_indexes, column);
        match self.absent {}
    }

    /// `AppKit.NSBrowser.scrollRowToVisible(_:inColumn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollRowToVisible(_:inColumn:)")
    )]
    pub fn scroll_row_to_visible(&self, row: isize, column: isize) {
        let _ = (row, column);
        match self.absent {}
    }
}

impl NsBrowser {
    /// `AppKit.NSBrowser.setTitle(_:ofColumn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTitle(_:ofColumn:)"))]
    pub fn set_title(&self, string: &str, column: isize) {
        let _ = (string, column);
        match self.absent {}
    }

    /// `AppKit.NSBrowser.title(ofColumn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "title(ofColumn:)"))]
    pub fn title(&self, column: isize) -> Option<String> {
        let _ = column;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.pathSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathSeparator"))]
    pub fn path_separator(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.pathSeparator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathSeparator", set))]
    pub fn set_path_separator(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.setPath(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setPath(_:)"))]
    pub fn set_path(&self, path: &str) -> bool {
        let _ = path;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.path()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path()"))]
    pub fn path(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSBrowser.path(toColumn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "path(toColumn:)"))]
    pub fn path_to_column(&self, column: isize) -> String {
        let _ = column;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.clickedColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clickedColumn"))]
    pub fn clicked_column(&self) -> isize {
        match self.absent {}
    }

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
}

impl NsBrowser {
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
}
