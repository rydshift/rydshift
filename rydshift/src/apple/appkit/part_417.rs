// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTableView {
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
}

impl NsTableView {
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
    pub fn set_dragging_source_operation_mask(&self, mask: NsDragOperation, is_local: bool) {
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
}

impl NsTableView {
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

    /// `AppKit.NSTableView.selectedRowIndexes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedRowIndexes"))]
    pub fn selected_row_indexes(&self) -> IndexSet {
        match self.absent {}
    }

    /// `AppKit.NSTableView.deselectColumn(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deselectColumn(_:)"))]
    pub fn deselect_column(&self, column: isize) {
        let _ = column;
        match self.absent {}
    }

    /// `AppKit.NSTableView.deselectRow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deselectRow(_:)"))]
    pub fn deselect_row(&self, row: isize) {
        let _ = row;
        match self.absent {}
    }

    /// `AppKit.NSTableView.selectedColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedColumn"))]
    pub fn selected_column(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTableView.selectedRow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedRow"))]
    pub fn selected_row(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTableView.isColumnSelected(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isColumnSelected(_:)"))]
    pub fn is_column_selected(&self, column: isize) -> bool {
        let _ = column;
        match self.absent {}
    }
}
