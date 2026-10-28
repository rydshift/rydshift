// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsGridRow {
    /// Sets `AppKit.NSGridRow.topPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topPadding", set))]
    pub fn set_top_padding(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridRow.bottomPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomPadding"))]
    pub fn bottom_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridRow.bottomPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomPadding", set))]
    pub fn set_bottom_padding(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridRow.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSGridRow.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGridRow.mergeCells(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mergeCells(in:)"))]
    pub fn merge_cells(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSGridRow.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsGridRow> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSGridRow.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsGridRow {
        main.never()
    }
}

/// `AppKit.NSGridRow.Alignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSGridRow.Alignment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsGridRowAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inherited"))]
    Inherited,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "firstBaseline"))]
    FirstBaseline,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lastBaseline"))]
    LastBaseline,
}

/// `AppKit.NSGridView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSGridView", main_actor)
)]
pub struct NsGridView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsGridView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsGridView {
    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSGridView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsGridView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsGridView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
