// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsBrowser {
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
}

impl NsBrowser {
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

    /// `AppKit.NSBrowser.frame(ofColumn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "frame(ofColumn:)"))]
    pub fn frame_of_column(&self, column: isize) -> CgRect {
        let _ = column;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.frame(ofInsideOfColumn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "frame(ofInsideOfColumn:)"))]
    pub fn frame_of_inside_of_column(&self, column: isize) -> CgRect {
        let _ = column;
        match self.absent {}
    }
}

impl NsBrowser {
    /// `AppKit.NSBrowser.frame(ofRow:inColumn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "frame(ofRow:inColumn:)"))]
    pub fn frame_of_row_in_column(&self, row: isize, column: isize) -> CgRect {
        let _ = (row, column);
        match self.absent {}
    }

    /// `AppKit.NSBrowser.columnWidth(forColumnContentWidth:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "columnWidth(forColumnContentWidth:)")
    )]
    pub fn column_width(&self, column_content_width: f64) -> f64 {
        let _ = column_content_width;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.columnContentWidth(forColumnWidth:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "columnContentWidth(forColumnWidth:)")
    )]
    pub fn column_content_width(&self, column_width: f64) -> f64 {
        let _ = column_width;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.columnResizingType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "columnResizingType"))]
    pub fn column_resizing_type(&self) -> NsBrowserColumnResizingType {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.columnResizingType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "columnResizingType", set))]
    pub fn set_column_resizing_type(&self, value: NsBrowserColumnResizingType) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.prefersAllColumnUserResizing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersAllColumnUserResizing")
    )]
    pub fn prefers_all_column_user_resizing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.prefersAllColumnUserResizing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersAllColumnUserResizing", set)
    )]
    pub fn set_prefers_all_column_user_resizing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.setWidth(_:ofColumn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setWidth(_:ofColumn:)"))]
    pub fn set_width(&self, column_width: f64, column_index: isize) {
        let _ = (column_width, column_index);
        match self.absent {}
    }

    /// `AppKit.NSBrowser.width(ofColumn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "width(ofColumn:)"))]
    pub fn width(&self, column: isize) -> f64 {
        let _ = column;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.rowHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowHeight"))]
    pub fn row_height(&self) -> f64 {
        match self.absent {}
    }
}
