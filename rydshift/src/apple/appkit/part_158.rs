// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsGridColumn {
    /// `AppKit.NSGridColumn.gridView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gridView"))]
    pub fn grid_view(&self) -> Option<NsGridView> {
        match self.absent {}
    }

    /// `AppKit.NSGridColumn.numberOfCells`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfCells"))]
    pub fn number_of_cells(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSGridColumn.cell(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cell(at:)"))]
    pub fn cell(&self, index: isize) -> NsGridCell {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSGridColumn.xPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "xPlacement"))]
    pub fn x_placement(&self) -> NsGridCellPlacement {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridColumn.xPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "xPlacement", set))]
    pub fn set_x_placement(&self, value: NsGridCellPlacement) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridColumn.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "width"))]
    pub fn width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridColumn.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "width", set))]
    pub fn set_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridColumn.leadingPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leadingPadding"))]
    pub fn leading_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridColumn.leadingPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leadingPadding", set))]
    pub fn set_leading_padding(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridColumn.trailingPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailingPadding"))]
    pub fn trailing_padding(&self) -> f64 {
        match self.absent {}
    }
}

impl NsGridColumn {
    /// Sets `AppKit.NSGridColumn.trailingPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailingPadding", set))]
    pub fn set_trailing_padding(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridColumn.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridColumn.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridColumn.mergeCells(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mergeCells(in:)"))]
    pub fn merge_cells(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSGridColumn.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsGridColumn> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSGridColumn.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsGridColumn {
        main.never()
    }
}

/// `AppKit.NSGridRow`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSGridRow", main_actor))]
pub struct NsGridRow {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsGridRow {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsGridRow {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSGridRow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsGridRow> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsGridRow) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsGridRow {
    /// `AppKit.NSGridRow.gridView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gridView"))]
    pub fn grid_view(&self) -> Option<NsGridView> {
        match self.absent {}
    }

    /// `AppKit.NSGridRow.numberOfCells`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfCells"))]
    pub fn number_of_cells(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSGridRow.cell(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cell(at:)"))]
    pub fn cell(&self, index: isize) -> NsGridCell {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSGridRow.yPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "yPlacement"))]
    pub fn y_placement(&self) -> NsGridCellPlacement {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridRow.yPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "yPlacement", set))]
    pub fn set_y_placement(&self, value: NsGridCellPlacement) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridRow.rowAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowAlignment"))]
    pub fn row_alignment(&self) -> NsGridRowAlignment {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridRow.rowAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowAlignment", set))]
    pub fn set_row_alignment(&self, value: NsGridRowAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridRow.height`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "height"))]
    pub fn height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridRow.height`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "height", set))]
    pub fn set_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridRow.topPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topPadding"))]
    pub fn top_padding(&self) -> f64 {
        match self.absent {}
    }
}
