// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMatrix {
    /// `AppKit.NSMatrix.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsMatrix {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSMatrix.init(frame:mode:prototype:numberOfRows:numberOfColumns:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(frame:mode:prototype:numberOfRows:numberOfColumns:)")
    )]
    pub fn with_frame_mode_prototype_number_of_rows_number_of_columns(
        main: MainThread,
        frame_rect: CgRect,
        mode: NsMatrixMode,
        cell: &NsCell,
        rows_high: isize,
        cols_wide: isize,
    ) -> NsMatrix {
        let _ = (frame_rect, mode, cell, rows_high, cols_wide);
        main.never()
    }

    /// `AppKit.NSMatrix.prototype`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prototype"))]
    pub fn prototype(&self) -> Option<NsCell> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMatrix.prototype`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prototype", set))]
    pub fn set_prototype(&self, value: Option<&NsCell>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.makeCell(atRow:column:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeCell(atRow:column:)"))]
    pub fn make_cell(&self, row: isize, col: isize) -> NsCell {
        let _ = (row, col);
        match self.absent {}
    }

    /// `AppKit.NSMatrix.mode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mode"))]
    pub fn mode(&self) -> NsMatrixMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSMatrix.mode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mode", set))]
    pub fn set_mode(&self, value: NsMatrixMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.allowsEmptySelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsEmptySelection"))]
    pub fn allows_empty_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMatrix.allowsEmptySelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsEmptySelection", set))]
    pub fn set_allows_empty_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.cells`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cells"))]
    pub fn cells(&self) -> Vec<NsCell> {
        match self.absent {}
    }
}

impl NsMatrix {
    /// `AppKit.NSMatrix.selectedCells`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedCells"))]
    pub fn selected_cells(&self) -> Vec<NsCell> {
        match self.absent {}
    }

    /// `AppKit.NSMatrix.selectedRow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedRow"))]
    pub fn selected_row(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSMatrix.selectedColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedColumn"))]
    pub fn selected_column(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSMatrix.isSelectionByRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelectionByRect"))]
    pub fn is_selection_by_rect(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMatrix.isSelectionByRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelectionByRect", set))]
    pub fn set_is_selection_by_rect(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.setSelectionFrom(_:to:anchor:highlight:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setSelectionFrom(_:to:anchor:highlight:)")
    )]
    pub fn set_selection_from(
        &self,
        start_pos: isize,
        end_pos: isize,
        anchor_pos: isize,
        lit: bool,
    ) {
        let _ = (start_pos, end_pos, anchor_pos, lit);
        match self.absent {}
    }

    /// `AppKit.NSMatrix.deselectSelectedCell()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deselectSelectedCell()"))]
    pub fn deselect_selected_cell(&self) {
        match self.absent {}
    }

    /// `AppKit.NSMatrix.deselectAllCells()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deselectAllCells()"))]
    pub fn deselect_all_cells(&self) {
        match self.absent {}
    }

    /// `AppKit.NSMatrix.selectCell(atRow:column:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectCell(atRow:column:)"))]
    pub fn select_cell_at_row_column(&self, row: isize, col: isize) {
        let _ = (row, col);
        match self.absent {}
    }

    /// `AppKit.NSMatrix.selectAll(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectAll(_:)"))]
    pub fn select_all(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsMatrix {
    /// `AppKit.NSMatrix.selectCell(withTag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectCell(withTag:)"))]
    pub fn select_cell_with_tag(&self, tag: isize) -> bool {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.cellSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cellSize"))]
    pub fn cell_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSMatrix.cellSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cellSize", set))]
    pub fn set_cell_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.intercellSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intercellSpacing"))]
    pub fn intercell_spacing(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSMatrix.intercellSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intercellSpacing", set))]
    pub fn set_intercell_spacing(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.setScrollable(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setScrollable(_:)"))]
    pub fn set_scrollable(&self, flag: bool) {
        let _ = flag;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSMatrix.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.cellBackgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cellBackgroundColor"))]
    pub fn cell_background_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMatrix.cellBackgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cellBackgroundColor", set))]
    pub fn set_cell_background_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }
}
