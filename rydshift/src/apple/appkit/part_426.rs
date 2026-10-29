// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTableView {
    /// `AppKit.NSTableView.isRowSelected(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isRowSelected(_:)"))]
    pub fn is_row_selected(&self, row: isize) -> bool {
        let _ = row;
        match self.absent {}
    }

    /// `AppKit.NSTableView.numberOfSelectedColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfSelectedColumns"))]
    pub fn number_of_selected_columns(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTableView.numberOfSelectedRows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfSelectedRows"))]
    pub fn number_of_selected_rows(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTableView.allowsTypeSelect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsTypeSelect"))]
    pub fn allows_type_select(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.allowsTypeSelect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsTypeSelect", set))]
    pub fn set_allows_type_select(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> NsTableViewStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&self, value: NsTableViewStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.effectiveStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "effectiveStyle"))]
    pub fn effective_style(&self) -> NsTableViewStyle {
        match self.absent {}
    }

    /// `AppKit.NSTableView.selectionHighlightStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionHighlightStyle"))]
    pub fn selection_highlight_style(&self) -> NsTableViewSelectionHighlightStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.selectionHighlightStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectionHighlightStyle", set)
    )]
    pub fn set_selection_highlight_style(&self, value: NsTableViewSelectionHighlightStyle) {
        let _ = value;
        match self.absent {}
    }
}

impl NsTableView {
    /// `AppKit.NSTableView.draggingDestinationFeedbackStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "draggingDestinationFeedbackStyle")
    )]
    pub fn dragging_destination_feedback_style(
        &self,
    ) -> NsTableViewDraggingDestinationFeedbackStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.draggingDestinationFeedbackStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "draggingDestinationFeedbackStyle", set)
    )]
    pub fn set_dragging_destination_feedback_style(
        &self,
        value: NsTableViewDraggingDestinationFeedbackStyle,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.rect(ofColumn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rect(ofColumn:)"))]
    pub fn rect_of_column(&self, column: isize) -> CgRect {
        let _ = column;
        match self.absent {}
    }

    /// `AppKit.NSTableView.rect(ofRow:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rect(ofRow:)"))]
    pub fn rect_of_row(&self, row: isize) -> CgRect {
        let _ = row;
        match self.absent {}
    }

    /// `AppKit.NSTableView.columnIndexes(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "columnIndexes(in:)"))]
    pub fn column_indexes(&self, rect: CgRect) -> IndexSet {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSTableView.rows(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rows(in:)"))]
    pub fn rows(&self, rect: CgRect) -> NsRange {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSTableView.column(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "column(at:)"))]
    pub fn column_at(&self, point: CgPoint) -> isize {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSTableView.row(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "row(at:)"))]
    pub fn row_at(&self, point: CgPoint) -> isize {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSTableView.frameOfCell(atColumn:row:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "frameOfCell(atColumn:row:)"))]
    pub fn frame_of_cell(&self, column: isize, row: isize) -> CgRect {
        let _ = (column, row);
        match self.absent {}
    }

    /// `AppKit.NSTableView.autosaveTableColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autosaveTableColumns"))]
    pub fn autosave_table_columns(&self) -> bool {
        match self.absent {}
    }
}
