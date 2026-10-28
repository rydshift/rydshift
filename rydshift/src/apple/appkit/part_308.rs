// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
