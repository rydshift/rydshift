// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTableHeaderCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTableHeaderCell", main_actor)
)]
pub struct NsTableHeaderCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTableHeaderCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTableHeaderCell {
    /// The value as a `AppKit.NSTextFieldCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text_field_cell(&self) -> NsTextFieldCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSActionCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_action_cell(&self) -> NsActionCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTableHeaderCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTableHeaderCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTableHeaderCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTableHeaderCell {
    /// `AppKit.NSTableHeaderCell.drawSortIndicator(withFrame:in:ascending:priority:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawSortIndicator(withFrame:in:ascending:priority:)")
    )]
    pub fn draw_sort_indicator(
        &self,
        cell_frame: CgRect,
        control_view: &NsView,
        ascending: bool,
        priority: isize,
    ) {
        let _ = (cell_frame, control_view, ascending, priority);
        match self.absent {}
    }

    /// `AppKit.NSTableHeaderCell.sortIndicatorRect(forBounds:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "sortIndicatorRect(forBounds:)")
    )]
    pub fn sort_indicator_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSTableHeaderCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsTableHeaderCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSTableHeaderCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsTableHeaderCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTableHeaderCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTableHeaderCell {
        main.never()
    }
}

/// `AppKit.NSTableHeaderView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTableHeaderView", main_actor)
)]
pub struct NsTableHeaderView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTableHeaderView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTableHeaderView {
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

    /// The value, where `object` is a `AppKit.NSTableHeaderView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTableHeaderView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTableHeaderView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTableHeaderView {
    /// `AppKit.NSTableHeaderView.tableView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tableView"))]
    pub fn table_view(&self) -> Option<NsTableView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableHeaderView.tableView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tableView", set))]
    pub fn set_table_view(&self, value: Option<&NsTableView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableHeaderView.draggedColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggedColumn"))]
    pub fn dragged_column(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTableHeaderView.draggedDistance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggedDistance"))]
    pub fn dragged_distance(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSTableHeaderView.resizedColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resizedColumn"))]
    pub fn resized_column(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTableHeaderView.headerRect(ofColumn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "headerRect(ofColumn:)"))]
    pub fn header_rect(&self, column: isize) -> CgRect {
        let _ = column;
        match self.absent {}
    }

    /// `AppKit.NSTableHeaderView.column(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "column(at:)"))]
    pub fn column(&self, point: CgPoint) -> isize {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSTableHeaderView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsTableHeaderView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSTableHeaderView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsTableHeaderView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTableHeaderView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTableHeaderView {
        main.never()
    }
}
