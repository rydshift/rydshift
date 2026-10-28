// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTableView {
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

    /// Sets `AppKit.NSTableView.autosaveTableColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autosaveTableColumns", set))]
    pub fn set_autosave_table_columns(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.editColumn(_:row:with:select:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "editColumn(_:row:with:select:)")
    )]
    pub fn edit_column(&self, column: isize, row: isize, event: Option<&NsEvent>, select: bool) {
        let _ = (column, row, event, select);
        match self.absent {}
    }

    /// `AppKit.NSTableView.drawRow(_:clipRect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawRow(_:clipRect:)"))]
    pub fn draw_row(&self, row: isize, clip_rect: CgRect) {
        let _ = (row, clip_rect);
        match self.absent {}
    }

    /// `AppKit.NSTableView.highlightSelection(inClipRect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "highlightSelection(inClipRect:)")
    )]
    pub fn highlight_selection(&self, clip_rect: CgRect) {
        let _ = clip_rect;
        match self.absent {}
    }
}

impl NsTableView {
    /// `AppKit.NSTableView.drawGrid(inClipRect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawGrid(inClipRect:)"))]
    pub fn draw_grid(&self, clip_rect: CgRect) {
        let _ = clip_rect;
        match self.absent {}
    }

    /// `AppKit.NSTableView.drawBackground(inClipRect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawBackground(inClipRect:)"))]
    pub fn draw_background(&self, clip_rect: CgRect) {
        let _ = clip_rect;
        match self.absent {}
    }

    /// `AppKit.NSTableView.view(atColumn:row:makeIfNecessary:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "view(atColumn:row:makeIfNecessary:)")
    )]
    pub fn view(&self, column: isize, row: isize, make_if_necessary: bool) -> Option<NsView> {
        let _ = (column, row, make_if_necessary);
        match self.absent {}
    }

    /// `AppKit.NSTableView.rowView(atRow:makeIfNecessary:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rowView(atRow:makeIfNecessary:)")
    )]
    pub fn row_view(&self, row: isize, make_if_necessary: bool) -> Option<NsTableRowView> {
        let _ = (row, make_if_necessary);
        match self.absent {}
    }

    /// `AppKit.NSTableView.row(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "row(for:)"))]
    pub fn row_for(&self, view: &NsView) -> isize {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSTableView.column(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "column(for:)"))]
    pub fn column_for(&self, view: &NsView) -> isize {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSTableView.makeView(withIdentifier:owner:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeView(withIdentifier:owner:)")
    )]
    pub fn make_view(
        &self,
        identifier: &NsUserInterfaceItemIdentifier,
        owner: Option<&NsObject>,
    ) -> Option<NsView> {
        let _ = (identifier, owner);
        match self.absent {}
    }

    /// `AppKit.NSTableView.enumerateAvailableRowViews(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "enumerateAvailableRowViews(_:)", callback = "during")
    )]
    pub fn enumerate_available_row_views(&self, handler: Box<dyn FnMut(NsTableRowView, isize)>) {
        let _ = handler;
        match self.absent {}
    }

    /// `AppKit.NSTableView.floatsGroupRows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "floatsGroupRows"))]
    pub fn floats_group_rows(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.floatsGroupRows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "floatsGroupRows", set))]
    pub fn set_floats_group_rows(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
