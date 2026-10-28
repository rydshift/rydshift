// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTableView {
    /// `AppKit.NSTableView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsTableView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSTableView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsTableView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTableView.headerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerView"))]
    pub fn header_view(&self) -> Option<NsTableHeaderView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.headerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerView", set))]
    pub fn set_header_view(&self, value: Option<&NsTableHeaderView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.cornerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerView"))]
    pub fn corner_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.cornerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerView", set))]
    pub fn set_corner_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.allowsColumnReordering`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsColumnReordering"))]
    pub fn allows_column_reordering(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.allowsColumnReordering`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsColumnReordering", set)
    )]
    pub fn set_allows_column_reordering(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.allowsColumnResizing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsColumnResizing"))]
    pub fn allows_column_resizing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.allowsColumnResizing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsColumnResizing", set))]
    pub fn set_allows_column_resizing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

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
