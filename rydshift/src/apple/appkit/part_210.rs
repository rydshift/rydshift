// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `AppKit.NSGridRow.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSGridRow.Alignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSGridRow.Alignment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGridRowAlignment(pub isize);

impl NsGridRowAlignment {
    /// `AppKit.NSGridRow.Alignment.inherited`.
    pub const INHERITED: NsGridRowAlignment = NsGridRowAlignment(0);

    /// `AppKit.NSGridRow.Alignment.none`.
    pub const NONE: NsGridRowAlignment = NsGridRowAlignment(1);

    /// `AppKit.NSGridRow.Alignment.firstBaseline`.
    pub const FIRST_BASELINE: NsGridRowAlignment = NsGridRowAlignment(2);

    /// `AppKit.NSGridRow.Alignment.lastBaseline`.
    pub const LAST_BASELINE: NsGridRowAlignment = NsGridRowAlignment(3);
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
