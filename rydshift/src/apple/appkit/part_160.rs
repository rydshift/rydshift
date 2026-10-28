// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsGridView {
    /// `AppKit.NSGridView.mergeCells(inHorizontalRange:verticalRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mergeCells(inHorizontalRange:verticalRange:)")
    )]
    pub fn merge_cells(&self, h_range: NsRange, v_range: NsRange) {
        let _ = (h_range, v_range);
        match self.absent {}
    }

    /// `AppKit.NSGridView.sizedForContent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sizedForContent"))]
    pub fn sized_for_content(main: MainThread) -> f64 {
        main.never()
    }

    /// `AppKit.NSGridView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsGridView {
        main.never()
    }
}

/// `AppKit.NSGroupTouchBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSGroupTouchBarItem", main_actor)
)]
pub struct NsGroupTouchBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsGroupTouchBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsGroupTouchBarItem {
    /// The value as a `AppKit.NSTouchBarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_touch_bar_item(&self) -> NsTouchBarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSGroupTouchBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsGroupTouchBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsGroupTouchBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
