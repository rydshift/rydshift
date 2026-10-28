// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTableView {
    /// `AppKit.NSTableView.scrollColumnToVisible(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollColumnToVisible(_:)"))]
    pub fn scroll_column_to_visible(&self, column: isize) {
        let _ = column;
        match self.absent {}
    }

    /// `AppKit.NSTableView.reloadData()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadData()"))]
    pub fn reload_data(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTableView.noteNumberOfRowsChanged()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "noteNumberOfRowsChanged()"))]
    pub fn note_number_of_rows_changed(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTableView.reloadData(forRowIndexes:columnIndexes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "reloadData(forRowIndexes:columnIndexes:)")
    )]
    pub fn reload_data_for_row_indexes_column_indexes(
        &self,
        row_indexes: &IndexSet,
        column_indexes: &IndexSet,
    ) {
        let _ = (row_indexes, column_indexes);
        match self.absent {}
    }

    /// `AppKit.NSTableView.editedColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "editedColumn"))]
    pub fn edited_column(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTableView.editedRow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "editedRow"))]
    pub fn edited_row(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTableView.clickedColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clickedColumn"))]
    pub fn clicked_column(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTableView.clickedRow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clickedRow"))]
    pub fn clicked_row(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTableView.sortDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sortDescriptors"))]
    pub fn sort_descriptors(&self) -> Vec<NsSortDescriptor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.sortDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sortDescriptors", set))]
    pub fn set_sort_descriptors(&self, value: &[&NsSortDescriptor]) {
        let _ = value;
        match self.absent {}
    }
}

impl NsTableView {
    /// `AppKit.NSTableView.setIndicatorImage(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setIndicatorImage(_:in:)"))]
    pub fn set_indicator_image(&self, image: Option<&NsImage>, table_column: &NsTableColumn) {
        let _ = (image, table_column);
        match self.absent {}
    }

    /// `AppKit.NSTableView.indicatorImage(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indicatorImage(in:)"))]
    pub fn indicator_image(&self, table_column: &NsTableColumn) -> Option<NsImage> {
        let _ = table_column;
        match self.absent {}
    }

    /// `AppKit.NSTableView.highlightedTableColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "highlightedTableColumn"))]
    pub fn highlighted_table_column(&self) -> Option<NsTableColumn> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.highlightedTableColumn`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "highlightedTableColumn", set)
    )]
    pub fn set_highlighted_table_column(&self, value: Option<&NsTableColumn>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.verticalMotionCanBeginDrag`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "verticalMotionCanBeginDrag")
    )]
    pub fn vertical_motion_can_begin_drag(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.verticalMotionCanBeginDrag`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "verticalMotionCanBeginDrag", set)
    )]
    pub fn set_vertical_motion_can_begin_drag(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.canDragRows(with:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "canDragRows(with:at:)"))]
    pub fn can_drag_rows(&self, row_indexes: &IndexSet, mouse_down_point: CgPoint) -> bool {
        let _ = (row_indexes, mouse_down_point);
        match self.absent {}
    }

    /// `AppKit.NSTableView.setDraggingSourceOperationMask(_:forLocal:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDraggingSourceOperationMask(_:forLocal:)")
    )]
    pub fn set_dragging_source_operation_mask(&self, mask: &NsDragOperation, is_local: bool) {
        let _ = (mask, is_local);
        match self.absent {}
    }

    /// `AppKit.NSTableView.setDropRow(_:dropOperation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDropRow(_:dropOperation:)")
    )]
    pub fn set_drop_row(&self, row: isize, drop_operation: NsTableViewDropOperation) {
        let _ = (row, drop_operation);
        match self.absent {}
    }

    /// `AppKit.NSTableView.allowsMultipleSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsMultipleSelection"))]
    pub fn allows_multiple_selection(&self) -> bool {
        match self.absent {}
    }
}

impl NsTableView {
    /// Sets `AppKit.NSTableView.allowsMultipleSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsMultipleSelection", set)
    )]
    pub fn set_allows_multiple_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.allowsEmptySelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsEmptySelection"))]
    pub fn allows_empty_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.allowsEmptySelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsEmptySelection", set))]
    pub fn set_allows_empty_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.allowsColumnSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsColumnSelection"))]
    pub fn allows_column_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.allowsColumnSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsColumnSelection", set)
    )]
    pub fn set_allows_column_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.selectAll(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectAll(_:)"))]
    pub fn select_all(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTableView.deselectAll(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deselectAll(_:)"))]
    pub fn deselect_all(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTableView.selectColumnIndexes(_:byExtendingSelection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "selectColumnIndexes(_:byExtendingSelection:)")
    )]
    pub fn select_column_indexes(&self, indexes: &IndexSet, extend: bool) {
        let _ = (indexes, extend);
        match self.absent {}
    }

    /// `AppKit.NSTableView.selectRowIndexes(_:byExtendingSelection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "selectRowIndexes(_:byExtendingSelection:)")
    )]
    pub fn select_row_indexes(&self, indexes: &IndexSet, extend: bool) {
        let _ = (indexes, extend);
        match self.absent {}
    }

    /// `AppKit.NSTableView.selectedColumnIndexes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedColumnIndexes"))]
    pub fn selected_column_indexes(&self) -> IndexSet {
        match self.absent {}
    }
}
