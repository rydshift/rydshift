// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsBrowser {
    /// `AppKit.NSBrowser.separatesColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatesColumns"))]
    pub fn separates_columns(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.separatesColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatesColumns", set))]
    pub fn set_separates_columns(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.isTitled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTitled"))]
    pub fn is_titled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.isTitled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTitled", set))]
    pub fn set_is_titled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.minColumnWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minColumnWidth"))]
    pub fn min_column_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.minColumnWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minColumnWidth", set))]
    pub fn set_min_column_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.maxVisibleColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxVisibleColumns"))]
    pub fn max_visible_columns(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.maxVisibleColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxVisibleColumns", set))]
    pub fn set_max_visible_columns(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.allowsMultipleSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsMultipleSelection"))]
    pub fn allows_multiple_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.allowsMultipleSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsMultipleSelection", set)
    )]
    pub fn set_allows_multiple_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsBrowser {
    /// `AppKit.NSBrowser.allowsBranchSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsBranchSelection"))]
    pub fn allows_branch_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.allowsBranchSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsBranchSelection", set)
    )]
    pub fn set_allows_branch_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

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
}

impl NsBrowser {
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
}
