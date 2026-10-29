// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsGridView {
    /// `AppKit.NSGridView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsGridView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSGridView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsGridView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSGridView.init(numberOfColumns:rows:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(numberOfColumns:rows:)"))]
    pub fn with_number_of_columns_rows(
        main: MainThread,
        column_count: isize,
        row_count: isize,
    ) -> NsGridView {
        let _ = (column_count, row_count);
        main.never()
    }

    /// `AppKit.NSGridView.init(views:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(views:)"))]
    pub fn with_views(main: MainThread, rows: &[&[&NsView]]) -> NsGridView {
        let _ = rows;
        main.never()
    }

    /// `AppKit.NSGridView.numberOfRows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfRows"))]
    pub fn number_of_rows(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSGridView.numberOfColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfColumns"))]
    pub fn number_of_columns(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSGridView.row(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "row(at:)"))]
    pub fn row(&self, index: isize) -> NsGridRow {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSGridView.index(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(of:)"))]
    pub fn index_of_ns_grid_row(&self, row: &NsGridRow) -> isize {
        let _ = row;
        match self.absent {}
    }

    /// `AppKit.NSGridView.column(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "column(at:)"))]
    pub fn column(&self, index: isize) -> NsGridColumn {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSGridView.index(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(of:)"))]
    pub fn index_of_ns_grid_column(&self, column: &NsGridColumn) -> isize {
        let _ = column;
        match self.absent {}
    }
}

impl NsGridView {
    /// `AppKit.NSGridView.cell(atColumnIndex:rowIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "cell(atColumnIndex:rowIndex:)")
    )]
    pub fn cell_at_column_index_row_index(
        &self,
        column_index: isize,
        row_index: isize,
    ) -> NsGridCell {
        let _ = (column_index, row_index);
        match self.absent {}
    }

    /// `AppKit.NSGridView.cell(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cell(for:)"))]
    pub fn cell_for(&self, view: &NsView) -> Option<NsGridCell> {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSGridView.addRow(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addRow(with:)"))]
    pub fn add_row(&self, views: &[&NsView]) -> NsGridRow {
        let _ = views;
        match self.absent {}
    }

    /// `AppKit.NSGridView.insertRow(at:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertRow(at:with:)"))]
    pub fn insert_row(&self, index: isize, views: &[&NsView]) -> NsGridRow {
        let _ = (index, views);
        match self.absent {}
    }

    /// `AppKit.NSGridView.moveRow(at:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveRow(at:to:)"))]
    pub fn move_row(&self, from_index: isize, to_index: isize) {
        let _ = (from_index, to_index);
        match self.absent {}
    }

    /// `AppKit.NSGridView.removeRow(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeRow(at:)"))]
    pub fn remove_row(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSGridView.addColumn(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addColumn(with:)"))]
    pub fn add_column(&self, views: &[&NsView]) -> NsGridColumn {
        let _ = views;
        match self.absent {}
    }

    /// `AppKit.NSGridView.insertColumn(at:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertColumn(at:with:)"))]
    pub fn insert_column(&self, index: isize, views: &[&NsView]) -> NsGridColumn {
        let _ = (index, views);
        match self.absent {}
    }

    /// `AppKit.NSGridView.moveColumn(at:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveColumn(at:to:)"))]
    pub fn move_column(&self, from_index: isize, to_index: isize) {
        let _ = (from_index, to_index);
        match self.absent {}
    }

    /// `AppKit.NSGridView.removeColumn(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeColumn(at:)"))]
    pub fn remove_column(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }
}

impl NsGridView {
    /// `AppKit.NSGridView.xPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "xPlacement"))]
    pub fn x_placement(&self) -> NsGridCellPlacement {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridView.xPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "xPlacement", set))]
    pub fn set_x_placement(&self, value: NsGridCellPlacement) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridView.yPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "yPlacement"))]
    pub fn y_placement(&self) -> NsGridCellPlacement {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridView.yPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "yPlacement", set))]
    pub fn set_y_placement(&self, value: NsGridCellPlacement) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridView.rowAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowAlignment"))]
    pub fn row_alignment(&self) -> NsGridRowAlignment {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridView.rowAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowAlignment", set))]
    pub fn set_row_alignment(&self, value: NsGridRowAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridView.rowSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowSpacing"))]
    pub fn row_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridView.rowSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowSpacing", set))]
    pub fn set_row_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridView.columnSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "columnSpacing"))]
    pub fn column_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridView.columnSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "columnSpacing", set))]
    pub fn set_column_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}
