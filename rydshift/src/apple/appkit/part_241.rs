// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMatrix {
    /// `AppKit.NSMatrix.drawsCellBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsCellBackground"))]
    pub fn draws_cell_background(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMatrix.drawsCellBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsCellBackground", set))]
    pub fn set_draws_cell_background(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground"))]
    pub fn draws_background(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMatrix.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground", set))]
    pub fn set_draws_background(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.setState(_:atRow:column:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setState(_:atRow:column:)"))]
    pub fn set_state(&self, value: isize, row: isize, col: isize) {
        let _ = (value, row, col);
        match self.absent {}
    }

    /// `AppKit.NSMatrix.numberOfRows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfRows"))]
    pub fn number_of_rows(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSMatrix.numberOfColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfColumns"))]
    pub fn number_of_columns(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSMatrix.cell(atRow:column:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cell(atRow:column:)"))]
    pub fn cell_at_row_column(&self, row: isize, col: isize) -> Option<NsCell> {
        let _ = (row, col);
        match self.absent {}
    }

    /// `AppKit.NSMatrix.cellFrame(atRow:column:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cellFrame(atRow:column:)"))]
    pub fn cell_frame(&self, row: isize, col: isize) -> CgRect {
        let _ = (row, col);
        match self.absent {}
    }

    /// `AppKit.NSMatrix.renewRows(_:columns:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "renewRows(_:columns:)"))]
    pub fn renew_rows(&self, new_rows: isize, new_cols: isize) {
        let _ = (new_rows, new_cols);
        match self.absent {}
    }
}

impl NsMatrix {
    /// `AppKit.NSMatrix.putCell(_:atRow:column:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "putCell(_:atRow:column:)"))]
    pub fn put_cell(&self, new_cell: &NsCell, row: isize, col: isize) {
        let _ = (new_cell, row, col);
        match self.absent {}
    }

    /// `AppKit.NSMatrix.addRow()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addRow()"))]
    pub fn add_row(&self) {
        match self.absent {}
    }

    /// `AppKit.NSMatrix.addRow(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addRow(with:)"))]
    pub fn add_row_with(&self, new_cells: &[&NsCell]) {
        let _ = new_cells;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.insertRow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertRow(_:)"))]
    pub fn insert_row(&self, row: isize) {
        let _ = row;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.insertRow(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertRow(_:with:)"))]
    pub fn insert_row_with(&self, row: isize, new_cells: Option<&[&NsCell]>) {
        let _ = (row, new_cells);
        match self.absent {}
    }

    /// `AppKit.NSMatrix.removeRow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeRow(_:)"))]
    pub fn remove_row(&self, row: isize) {
        let _ = row;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.addColumn()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addColumn()"))]
    pub fn add_column(&self) {
        match self.absent {}
    }

    /// `AppKit.NSMatrix.addColumn(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addColumn(with:)"))]
    pub fn add_column_with(&self, new_cells: &[&NsCell]) {
        let _ = new_cells;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.insertColumn(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertColumn(_:)"))]
    pub fn insert_column(&self, column: isize) {
        let _ = column;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.insertColumn(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertColumn(_:with:)"))]
    pub fn insert_column_with(&self, column: isize, new_cells: Option<&[&NsCell]>) {
        let _ = (column, new_cells);
        match self.absent {}
    }
}

impl NsMatrix {
    /// `AppKit.NSMatrix.removeColumn(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeColumn(_:)"))]
    pub fn remove_column(&self, col: isize) {
        let _ = col;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.cell(withTag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cell(withTag:)"))]
    pub fn cell_with_tag(&self, tag: isize) -> Option<NsCell> {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.autosizesCells`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autosizesCells"))]
    pub fn autosizes_cells(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMatrix.autosizesCells`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autosizesCells", set))]
    pub fn set_autosizes_cells(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.sizeToCells()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeToCells()"))]
    pub fn size_to_cells(&self) {
        match self.absent {}
    }

    /// `AppKit.NSMatrix.setValidateSize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setValidateSize(_:)"))]
    pub fn set_validate_size(&self, flag: bool) {
        let _ = flag;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.drawCell(atRow:column:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawCell(atRow:column:)"))]
    pub fn draw_cell(&self, row: isize, col: isize) {
        let _ = (row, col);
        match self.absent {}
    }

    /// `AppKit.NSMatrix.highlightCell(_:atRow:column:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "highlightCell(_:atRow:column:)")
    )]
    pub fn highlight_cell(&self, flag: bool, row: isize, col: isize) {
        let _ = (flag, row, col);
        match self.absent {}
    }

    /// `AppKit.NSMatrix.isAutoscroll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAutoscroll"))]
    pub fn is_autoscroll(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMatrix.isAutoscroll`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAutoscroll", set))]
    pub fn set_is_autoscroll(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
